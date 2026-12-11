"""FastAPI service backed by PostgreSQL for ChimSim community solutions and substances."""

from __future__ import annotations

import hashlib
import os
import re
import time
from contextlib import asynccontextmanager
from typing import Any

import psycopg
from fastapi import FastAPI, HTTPException, Query
from fastapi.middleware.cors import CORSMiddleware
from fastapi.middleware.gzip import GZipMiddleware
from psycopg.rows import dict_row
from pydantic import BaseModel, Field

from seed import ELEMENTS, approx_molar_mass, generate_rows

DATABASE_URL = os.environ.get(
    "DATABASE_URL",
    "postgresql://chimsim:chimsim_pg_local@db:5432/chimsim",
)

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
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_substances_order ON substances (is_user DESC, created_at DESC, id);
CREATE INDEX IF NOT EXISTS idx_substances_canon ON substances (canonical);
"""

INSERT_SQL = """
INSERT INTO substances (
    id, name, aliases, formula, canonical, category, phase,
    molarity, density, dhf_kj_mol, s_j_mol_k, acid_base, acid_base_val,
    solubility, melting_c, boiling_c, hazards, notes, author, is_user
) VALUES (
    %(id)s, %(name)s, %(aliases)s, %(formula)s, %(canonical)s, %(category)s, %(phase)s,
    %(molarity)s, %(density)s, %(dhf_kj_mol)s, %(s_j_mol_k)s, %(acid_base)s, %(acid_base_val)s,
    %(solubility)s, %(melting_c)s, %(boiling_c)s, %(hazards)s, %(notes)s, %(author)s, %(is_user)s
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
    author: str = Field(default="community", max_length=60)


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
    return {"ok": True, "total": total, "seed_count": seed_count, "user_count": user_count}


@app.get("/api/substances/status")
def status() -> dict[str, Any]:
    with _connect() as conn:
        total, seed_count, user_count = _stats(conn)
    return {"enabled": True, "total": total, "seed_count": seed_count, "user_count": user_count}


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
def create_substance(req: CreateSubstanceRequest) -> dict[str, Any]:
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
        "author": req.author.strip() or "community",
        "is_user": True,
    }

    with _connect() as conn:
        conn.execute(INSERT_SQL, record)
        conn.commit()
    return record
