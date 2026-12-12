#!/bin/sh
set -eu

OUT="/etc/nginx/conf.d/ai.inc"
UPSTREAM="$(printf '%s' "${AI_UPSTREAM:-}" | sed 's:/*$::')"
MODEL="${AI_MODEL:-chimsim-qwen2.5-0.5b-ro-q8_0.gguf}"
DB_UPSTREAM="$(printf '%s' "${DB_API_UPSTREAM:-}" | sed 's:/*$::')"

validate_http_url() {
    case "$1" in
        http://*|https://*) printf '%s' "$1" | tr -cd 'A-Za-z0-9.:/_-' ;;
        "") printf '' ;;
        *)
            echo "chimsim: ignoring invalid upstream URL '$1' (must start with http:// or https://)" >&2
            printf ''
            ;;
    esac
}

# Strip control characters, quotes, and semicolons to keep nginx and JSON blocks safe.
UPSTREAM="$(validate_http_url "${UPSTREAM}")"
DB_UPSTREAM="$(validate_http_url "${DB_UPSTREAM}")"
MODEL="$(printf '%s' "${MODEL}" | tr -cd 'A-Za-z0-9.:/_-')"

if [ -n "${UPSTREAM}" ] && [ -n "${MODEL}" ]; then
    if [ -n "${DB_UPSTREAM}" ]; then
        cat > "${OUT}" <<EOF
location = /api/ai/status {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 200 '{"enabled":true,"model":"${MODEL}","web_daily_limit":5,"desktop_daily_limit":10}';
}

location = /api/ai/quota {
    limit_except GET { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/ai/quota\$is_args\$args;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header CF-Connecting-IP \$http_cf_connecting_ip;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    add_header Cache-Control "no-store" always;
}

location = /api/ai/chat {
    client_max_body_size 32k;
    limit_except POST { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/ai/web/chat;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Content-Type "application/json";
    proxy_set_header CF-Connecting-IP \$http_cf_connecting_ip;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    proxy_read_timeout 180s;
    proxy_send_timeout 60s;
    proxy_buffering off;
}

location = /api/ai/desktop/chat {
    client_max_body_size 32k;
    limit_except POST { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/ai/desktop/chat;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Content-Type "application/json";
    proxy_set_header CF-Connecting-IP \$http_cf_connecting_ip;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    proxy_read_timeout 180s;
    proxy_send_timeout 60s;
    proxy_buffering off;
}
EOF
    else
        cat > "${OUT}" <<EOF
location = /api/ai/status {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 200 '{"enabled":true,"model":"${MODEL}"}';
}

location = /api/ai/chat {
    client_max_body_size 32k;
    limit_except POST { deny all; }
    proxy_pass ${UPSTREAM}/v1/chat/completions;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Content-Type "application/json";
    proxy_read_timeout 180s;
    proxy_send_timeout 60s;
    proxy_buffering off;
}
EOF
    fi
    # Pre-warm the configured model in LocalAI so it stays loaded on the GPU.
    (
        sleep 2
        wget -q -O /dev/null --header="Content-Type: application/json" \
            --post-data="{\"model\":\"${MODEL}\",\"messages\":[{\"role\":\"user\",\"content\":\"ping\"}],\"max_tokens\":1}" \
            "${UPSTREAM}/v1/chat/completions" >/dev/null 2>&1 || true
    ) &
else
    cat > "${OUT}" <<'EOF'
location = /api/ai/status {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 200 '{"enabled":false,"model":""}';
}

location = /api/ai/chat {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 503 '{"error":"AI_UPSTREAM is not configured on this server."}';
}
EOF
fi

if [ -n "${DB_UPSTREAM}" ]; then
    cat >> "${OUT}" <<EOF

location = /api/substances/status {
    proxy_pass ${DB_UPSTREAM}/api/substances/status;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    add_header Cache-Control "no-store" always;
}

location = /api/substances {
    client_max_body_size 64k;
    limit_except GET POST { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/substances\$is_args\$args;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Authorization \$http_authorization;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    proxy_read_timeout 60s;
    proxy_send_timeout 30s;
    add_header Cache-Control "no-store" always;
}

location = /api/reactions {
    client_max_body_size 64k;
    limit_except GET POST { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/reactions\$is_args\$args;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Authorization \$http_authorization;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    proxy_read_timeout 60s;
    proxy_send_timeout 30s;
    add_header Cache-Control "no-store" always;
}

location ^~ /api/auth/ {
    client_max_body_size 16k;
    limit_except GET POST { deny all; }
    proxy_pass ${DB_UPSTREAM}/api/auth/;
    proxy_http_version 1.1;
    proxy_set_header Host \$proxy_host;
    proxy_set_header Connection "";
    proxy_set_header Authorization \$http_authorization;
    proxy_set_header X-Real-IP \$remote_addr;
    proxy_set_header X-Forwarded-For \$proxy_add_x_forwarded_for;
    proxy_read_timeout 30s;
    proxy_send_timeout 15s;
    add_header Cache-Control "no-store" always;
}
EOF
else
    cat >> "${OUT}" <<'EOF'

location = /api/substances/status {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 200 '{"enabled":false,"auth_required":true,"daily_limit":50,"total":0,"seed_count":0,"user_count":0,"reaction_count":0}';
}

location = /api/substances {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 503 '{"error":"DB_API_UPSTREAM is not configured on this server."}';
}

location = /api/reactions {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 503 '{"error":"DB_API_UPSTREAM is not configured on this server."}';
}

location ^~ /api/auth/ {
    default_type application/json;
    add_header Cache-Control "no-store" always;
    return 503 '{"error":"DB_API_UPSTREAM is not configured on this server."}';
}
EOF
fi
