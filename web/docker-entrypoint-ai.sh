#!/bin/sh
set -eu

OUT="/etc/nginx/conf.d/ai.inc"
UPSTREAM="$(printf '%s' "${AI_UPSTREAM:-}" | sed 's:/*$::')"
MODEL="${AI_MODEL:-qwen2.5-0.5b-instruct-q4_k_m.gguf}"

if [ -n "${UPSTREAM}" ]; then
    case "${UPSTREAM}" in
        http://*|https://*) ;;
        *)
            echo "chimsim: ignoring invalid AI_UPSTREAM (must start with http:// or https://)" >&2
            UPSTREAM=""
            ;;
    esac
fi

# Strip control characters, quotes, and semicolons to keep nginx and JSON blocks safe.
UPSTREAM="$(printf '%s' "${UPSTREAM}" | tr -cd 'A-Za-z0-9.:/_-')"
MODEL="$(printf '%s' "${MODEL}" | tr -cd 'A-Za-z0-9.:/_-')"

if [ -n "${UPSTREAM}" ] && [ -n "${MODEL}" ]; then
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
