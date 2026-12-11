"""FastAPI service backed by PostgreSQL for ChimSim community solutions and substances."""

from __future__ import annotations

import hashlib
import hmac
import os
import re
import secrets
import time
from contextlib import asynccontextmanager
from typing import Any

import psycopg
from fastapi import FastAPI, Header, HTTPException, Query, Request
from fastapi.middleware.cors import CORSMiddleware
from fastapi.middleware.gzip import GZipMiddleware
from psycopg.rows import dict_row
from pydantic import BaseModel, Field

from seed import ELEMENTS, approx_molar_mass, generate_rows

DATABASE_URL = os.environ.get(
    "DATABASE_URL",
    "postgresql://chimsim:chimsim_pg_local@db:5432/chimsim",
)
DAILY_USER_LIMIT = max(1, int(os.environ.get("CHIMSIM_DAILY_LIMIT", "50")))
DAILY_REG_PER_IP = max(1, int(os.environ.get("CHIMSIM_REG_IP_LIMIT", "5")))
SESSION_TTL_DAYS = max(1, int(os.environ.get("CHIMSIM_SESSION_DAYS", "30")))

USERNAME_RE = re.compile(r"^[A-Za-z0-9_.-]{3,32}$")

ALLOWED_CATEGORIES = {
    "Allotrope", "Acid", "Base", "Oxide", "Salt", "Hydrate",
    "Organic", "Solution", "Buffer", "Indicator", "Ion", "Complex",
}
ALLOWED_PHASES = {"s", "l", "g", "aq", "?"}
ALLOWED_AB = {
    "Neutral", "StrongAcid", "WeakAcid", "StrongBase",
    "WeakBase", "Amphoteric", "Buffer",
}
ALLOWED_SOL = {
    "Soluble", "SlightlySoluble", "Insoluble", "Miscible",
    "ReactsWithWater", "GasSoluble", "GasLow", "NotApplicable",
}

SCHEMA_SQL = """
CREATE TABLE IF NOT EXISTS users (
    id             SERIAL PRIMARY KEY,
    username       TEXT NOT NULL,
    username_lower TEXT UNIQUE NOT NULL,
    password_hash  TEXT NOT NULL,
    created_ip     TEXT NOT NULL DEFAULT '',
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_users_created_ip ON users (created_ip, created_at);

CREATE TABLE IF NOT EXISTS sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions (user_id);

CREATE TABLE IF NOT EXISTS substances (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    aliases       TEXT NOT NULL DEFAULT '',
    formula       TEXT NOT NULL,
    canonical     TEXT NOT NULL,
    category      TEXT NOT NULL,
    phase         TEXT NOT NULL,
    molarity      DOUBLE PRECISION,
    density       DOUBLE PRECISION,
    dhf_kj_mol    DOUBLE PRECISION,
    s_j_mol_k     DOUBLE PRECISION,
    acid_base     TEXT NOT NULL DEFAULT 'Neutral',
    acid_base_val DOUBLE PRECISION,
    solubility    TEXT NOT NULL DEFAULT 'Soluble',
    melting_c     DOUBLE PRECISION,
    boiling_c     DOUBLE PRECISION,
    hazards       TEXT NOT NULL DEFAULT '',
    notes         TEXT NOT NULL DEFAULT '',
    author        TEXT NOT NULL DEFAULT 'seed',
    is_user       BOOLEAN NOT NULL DEFAULT FALSE,
    created_by    INTEGER REFERENCES users(id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE substances ADD COLUMN IF NOT EXISTS created_by INTEGER REFERENCES users(id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS idx_substances_order ON substances (is_user DESC, created_at DESC, id);
CREATE INDEX IF NOT EXISTS idx_substances_canon ON substances (canonical);
CREATE INDEX IF NOT EXISTS idx_substances_user_day ON substances (created_by, created_at) WHERE is_user = TRUE;
"""

INSERT_SQL = """
INSERT INTO substances (
    id, name, aliases, formula, canonical, category, phase,
    molarity, density, dhf_kj_mol, s_j_mol_k, acid_base, acid_base_val,
    solubility, melting_c, boiling_c, hazards, notes, author, is_user, created_by
) VALUES (
    %(id)s, %(name)s, %(aliases)s, %(formula)s, %(canonical)s, %(category)s, %(phase)s,
    %(molarity)s, %(density)s, %(dhf_kj_mol)s, %(s_j_mol_k)s, %(acid_base)s, %(acid_base_val)s,
    %(solubility)s, %(melting_c)s, %(boiling_c)s, %(hazards)s, %(notes)s, %(author)s, %(is_user)s, %(created_by)s
)
ON CONFLICT (id) DO NOTHING
"""


def _connect() -> psycopg.Connection[Any]:
    return psycopg.connect(DATABASE_URL, row_factory=dict_row)


def _init_and_seed() -> None:
    last_err: Exception | None = None
    for _ in range(30):
        try:
            with _connect() as conn:
                conn.execute(SCHEMA_SQL)
                cnt = conn.execute("SELECT COUNT(*) AS c FROM substances WHERE is_user = FALSE").fetchone()
                seed_count = int(cnt["c"]) if cnt else 0
                if seed_count < 10000:
                    rows = generate_rows()
                    for r in rows:
                        r.setdefault("created_by", None)
                    with conn.cursor() as cur:
                        cur.executemany(INSERT_SQL, rows)
                conn.commit()
                return
        except Exception as exc:  # pragma: no cover - startup retry
            last_err = exc
            time.sleep(1.5)
    raise RuntimeError(f"Failed to initialize PostgreSQL after retries: {last_err}")


@asynccontextmanager
async def lifespan(_app: FastAPI):
    _init_and_seed()
    yield


app = FastAPI(title="ChimSim PostgreSQL Substance API", lifespan=lifespan)
app.add_middleware(GZipMiddleware, minimum_size=512, compresslevel=6)
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_methods=["GET", "POST"],
    allow_headers=["*"],
)


class AuthCredentials(BaseModel):
    username: str = Field(min_length=3, max_length=32)
    password: str = Field(min_length=6, max_length=128)


class CreateSubstanceRequest(BaseModel):
    name: str = Field(min_length=2, max_length=120)
    formula: str = Field(min_length=1, max_length=80)
    aliases: str = Field(default="", max_length=180)
    category: str = Field(default="Solution")
    phase: str = Field(default="aq")
    molarity: float | None = None
    density: float | None = None
    dhf_kj_mol: float | None = None
    s_j_mol_k: float | None = None
    acid_base: str = Field(default="Neutral")
    acid_base_val: float | None = None
    solubility: str = Field(default="Soluble")
    melting_c: float | None = None
    boiling_c: float | None = None
    hazards: str = Field(default="", max_length=160)
    notes: str = Field(default="", max_length=400)
    author: str = Field(default="", max_length=60)


def _hash_password(password: str) -> str:
    salt = os.urandom(16)
    dk = hashlib.scrypt(password.encode("utf-8"), salt=salt, n=16384, r=8, p=1, dklen=32)
    return f"scrypt${salt.hex()}${dk.hex()}"


def _verify_password(password: str, stored: str) -> bool:
    try:
        scheme, salt_hex, dk_hex = stored.split("$", 2)
        if scheme != "scrypt":
            return False
        salt = bytes.fromhex(salt_hex)
        expected = bytes.fromhex(dk_hex)
    except ValueError:
        return False
    actual = hashlib.scrypt(password.encode("utf-8"), salt=salt, n=16384, r=8, p=1, dklen=32)
    return hmac.compare_digest(actual, expected)


def _hash_token(token: str) -> str:
    return hashlib.sha256(token.encode("utf-8")).hexdigest()


def _client_ip(request: Request) -> str:
    xff = request.headers.get("x-forwarded-for", "").strip()
    if xff:
        return xff.split(",")[0].strip()[:64]
    xri = request.headers.get("x-real-ip", "").strip()
    if xri:
        return xri[:64]
    return (request.client.host if request.client else "")[:64]


def _extract_bearer(authorization: str | None) -> str | None:
    if not authorization:
        return None
    parts = authorization.strip().split(None, 1)
    if len(parts) == 2 and parts[0].lower() == "bearer" and parts[1].strip():
        return parts[1].strip()
    return None


def _daily_used(conn: psycopg.Connection[Any], user_id: int) -> int:
    row = conn.execute(
        "SELECT COUNT(*) AS c FROM substances "
        "WHERE is_user = TRUE AND created_by = %s AND created_at >= NOW() - INTERVAL '24 hours'",
        (user_id,),
    ).fetchone()
    return int(row["c"]) if row else 0


def _create_session(conn: psycopg.Connection[Any], user_id: int) -> str:
    token = secrets.token_urlsafe(32)
    conn.execute("DELETE FROM sessions WHERE expires_at <= NOW()")
    conn.execute(
        "INSERT INTO sessions (token_hash, user_id, expires_at) "
        "VALUES (%s, %s, NOW() + make_interval(days => %s))",
        (_hash_token(token), user_id, SESSION_TTL_DAYS),
    )
    return token


def _require_user(conn: psycopg.Connection[Any], authorization: str | None) -> dict[str, Any]:
    token = _extract_bearer(authorization)
    if not token:
        raise HTTPException(status_code=401, detail="Sign in required to add custom substances.")
    row = conn.execute(
        """
        SELECT u.id, u.username
        FROM sessions s
        JOIN users u ON u.id = s.user_id
        WHERE s.token_hash = %s AND s.expires_at > NOW()
        """,
        (_hash_token(token),),
    ).fetchone()
    if not row:
        raise HTTPException(status_code=401, detail="Session expired or invalid. Please sign in again.")
    return row


def _validate_formula(raw: str) -> str:
    clean = re.sub(r"\s+", "", raw.strip()).replace("·", ".")
    if not clean or len(clean) > 80:
        raise HTTPException(status_code=400, detail="Formula must be 1..80 characters.")
    if not re.match(r"^[A-Za-z0-9()\[\].+\-\^{}]+$", clean):
        raise HTTPException(status_code=400, detail="Formula contains invalid characters.")
    for tok in re.findall(r"[A-Z][a-z]?", re.sub(r"\^.*$", "", clean)):
        if tok not in ELEMENTS:
            raise HTTPException(status_code=400, detail=f"Unknown element symbol '{tok}' in formula.")
    try:
        mm = approx_molar_mass(clean)
        if not (mm > 0.0):
            raise ValueError("zero mass")
    except Exception as exc:
        raise HTTPException(status_code=400, detail=f"Invalid formula syntax: {exc}") from exc
    return clean


def _normalize_opt(val: float | None, lo: float, hi: float, name: str) -> float | None:
    if val is None:
        return None
    if val != val or val < lo or val > hi:
        raise HTTPException(status_code=400, detail=f"{name} must be within [{lo}, {hi}].")
    return float(val)


def _stats(conn: psycopg.Connection[Any]) -> tuple[int, int, int]:
    row = conn.execute(
        "SELECT COUNT(*) AS total, "
        "COUNT(*) FILTER (WHERE is_user) AS user_count "
        "FROM substances"
    ).fetchone()
    total = int(row["total"]) if row else 0
    user_count = int(row["user_count"]) if row else 0
    return total, total - user_count, user_count


@app.get("/health")
def health() -> dict[str, Any]:
    with _connect() as conn:
        total, seed_count, user_count = _stats(conn)
    return {
        "ok": True,
        "total": total,
        "seed_count": seed_count,
        "user_count": user_count,
        "daily_limit": DAILY_USER_LIMIT,
    }


@app.get("/api/substances/status")
def status() -> dict[str, Any]:
    with _connect() as conn:
        total, seed_count, user_count = _stats(conn)
    return {
        "enabled": True,
        "auth_required": True,
        "daily_limit": DAILY_USER_LIMIT,
        "total": total,
        "seed_count": seed_count,
        "user_count": user_count,
    }


@app.post("/api/auth/register", status_code=201)
def register(creds: AuthCredentials, request: Request) -> dict[str, Any]:
    username = creds.username.strip()
    if not USERNAME_RE.match(username):
        raise HTTPException(
            status_code=400,
            detail="Username must be 3-32 characters (letters, digits, _, ., -).",
        )
    if len(creds.password) < 6:
        raise HTTPException(status_code=400, detail="Password must be at least 6 characters.")

    ip = _client_ip(request)
    pw_hash = _hash_password(creds.password)
    uname_lower = username.lower()

    with _connect() as conn:
        if ip:
            ip_row = conn.execute(
                "SELECT COUNT(*) AS c FROM users WHERE created_ip = %s AND created_at >= NOW() - INTERVAL '24 hours'",
                (ip,),
            ).fetchone()
            if ip_row and int(ip_row["c"]) >= DAILY_REG_PER_IP:
                raise HTTPException(
                    status_code=429,
                    detail="Too many accounts created from this IP in the last 24h.",
                )
        existing = conn.execute(
            "SELECT id FROM users WHERE username_lower = %s",
            (uname_lower,),
        ).fetchone()
        if existing:
            raise HTTPException(status_code=409, detail="Username is already taken.")

        user = conn.execute(
            "INSERT INTO users (username, username_lower, password_hash, created_ip) "
            "VALUES (%s, %s, %s, %s) RETURNING id, username",
            (username, uname_lower, pw_hash, ip),
        ).fetchone()
        assert user is not None
        token = _create_session(conn, int(user["id"]))
        conn.commit()

    return {
        "token": token,
        "username": user["username"],
        "daily_used": 0,
        "daily_limit": DAILY_USER_LIMIT,
        "daily_remaining": DAILY_USER_LIMIT,
    }


@app.post("/api/auth/login")
def login(creds: AuthCredentials) -> dict[str, Any]:
    uname_lower = creds.username.strip().lower()
    with _connect() as conn:
        user = conn.execute(
            "SELECT id, username, password_hash FROM users WHERE username_lower = %s",
            (uname_lower,),
        ).fetchone()
        if not user or not _verify_password(creds.password, user["password_hash"]):
            raise HTTPException(status_code=401, detail="Invalid username or password.")
        token = _create_session(conn, int(user["id"]))
        used = _daily_used(conn, int(user["id"]))
        conn.commit()

    return {
        "token": token,
        "username": user["username"],
        "daily_used": used,
        "daily_limit": DAILY_USER_LIMIT,
        "daily_remaining": max(0, DAILY_USER_LIMIT - used),
    }


@app.get("/api/auth/me")
def auth_me(authorization: str | None = Header(default=None)) -> dict[str, Any]:
    with _connect() as conn:
        user = _require_user(conn, authorization)
        used = _daily_used(conn, int(user["id"]))
    return {
        "username": user["username"],
        "daily_used": used,
        "daily_limit": DAILY_USER_LIMIT,
        "daily_remaining": max(0, DAILY_USER_LIMIT - used),
    }


@app.post("/api/auth/logout")
def logout(authorization: str | None = Header(default=None)) -> dict[str, Any]:
    token = _extract_bearer(authorization)
    if token:
        with _connect() as conn:
            conn.execute("DELETE FROM sessions WHERE token_hash = %s", (_hash_token(token),))
            conn.commit()
    return {"ok": True}


@app.get("/api/substances")
def list_substances(
    limit: int = Query(default=20000, ge=1, le=50000),
    offset: int = Query(default=0, ge=0),
    user_only: bool = Query(default=False),
) -> dict[str, Any]:
    where = "WHERE is_user = TRUE " if user_only else ""
    with _connect() as conn:
        total, seed_count, user_count = _stats(conn)
        rows = conn.execute(
            f"""
            SELECT id, name, aliases, formula, category, phase,
                   molarity, density, dhf_kj_mol, s_j_mol_k,
                   acid_base, acid_base_val, solubility,
                   melting_c, boiling_c, hazards, notes, author, is_user
            FROM substances
            {where}
            ORDER BY is_user DESC, created_at DESC, id ASC
            LIMIT %s OFFSET %s
            """,
            (limit, offset),
        ).fetchall()
    return {
        "total": total,
        "seed_count": seed_count,
        "user_count": user_count,
        "items": rows,
    }


@app.post("/api/substances", status_code=201)
def create_substance(
    req: CreateSubstanceRequest,
    authorization: str | None = Header(default=None),
) -> dict[str, Any]:
    name = req.name.strip()
    if len(name) < 2:
        raise HTTPException(status_code=400, detail="Name must be at least 2 characters.")
    if req.category not in ALLOWED_CATEGORIES:
        raise HTTPException(status_code=400, detail=f"Invalid category '{req.category}'.")
    if req.phase not in ALLOWED_PHASES:
        raise HTTPException(status_code=400, detail=f"Invalid phase '{req.phase}'.")
    if req.acid_base not in ALLOWED_AB:
        raise HTTPException(status_code=400, detail=f"Invalid acid_base '{req.acid_base}'.")
    if req.solubility not in ALLOWED_SOL:
        raise HTTPException(status_code=400, detail=f"Invalid solubility '{req.solubility}'.")

    formula = _validate_formula(req.formula)
    molarity = _normalize_opt(req.molarity, 1e-6, 100.0, "molarity")
    density = _normalize_opt(req.density, 1e-5, 30.0, "density")
    dhf = _normalize_opt(req.dhf_kj_mol, -50000.0, 50000.0, "dhf_kj_mol")
    s_val = _normalize_opt(req.s_j_mol_k, 0.0, 5000.0, "s_j_mol_k")
    ab_val = _normalize_opt(req.acid_base_val, -20.0, 30.0, "acid_base_val")
    mp = _normalize_opt(req.melting_c, -273.15, 6000.0, "melting_c")
    bp = _normalize_opt(req.boiling_c, -273.15, 10000.0, "boiling_c")

    slug = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")[:24] or "entry"
    nonce = hashlib.sha1(f"{name}|{formula}|{time.time_ns()}".encode("utf-8")).hexdigest()[:10]
    rid = f"usr_{slug}_{nonce}"

    with _connect() as conn:
        user = _require_user(conn, authorization)
        user_id = int(user["id"])
        username = str(user["username"])
        # Serialize per-user writes so concurrent requests cannot race past DAILY_USER_LIMIT.
        conn.execute("SELECT id FROM users WHERE id = %s FOR UPDATE", (user_id,))
        used = _daily_used(conn, user_id)
        if used >= DAILY_USER_LIMIT:
            raise HTTPException(
                status_code=429,
                detail=f"Daily limit reached ({used}/{DAILY_USER_LIMIT} custom substances in the last 24h).",
            )

        extra_author = req.author.strip()
        if not extra_author or extra_author.lower() == username.lower():
            author = username
        else:
            author = f"{username} ({extra_author[:32]})"

        record = {
            "id": rid,
            "name": name,
            "aliases": req.aliases.strip(),
            "formula": formula,
            "canonical": formula,
            "category": req.category,
            "phase": req.phase,
            "molarity": molarity,
            "density": density,
            "dhf_kj_mol": dhf,
            "s_j_mol_k": s_val,
            "acid_base": req.acid_base,
            "acid_base_val": ab_val,
            "solubility": req.solubility,
            "melting_c": mp,
            "boiling_c": bp,
            "hazards": req.hazards.strip(),
            "notes": req.notes.strip(),
            "author": author,
            "is_user": True,
            "created_by": user_id,
        }
        conn.execute(INSERT_SQL, record)
        conn.commit()

    new_used = used + 1
    out = {k: v for k, v in record.items() if k != "created_by"}
    out["daily_used"] = new_used
    out["daily_limit"] = DAILY_USER_LIMIT
    out["daily_remaining"] = max(0, DAILY_USER_LIMIT - new_used)
    return out
