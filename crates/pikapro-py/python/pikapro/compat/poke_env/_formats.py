"""pikapro format ids and the Showdown format ids poke-env expects."""

from __future__ import annotations

from functools import lru_cache

import pikapro

_CURRENT = next(r for r in pikapro.regulations() if r["current"])

# The ids pikapro-showdown-server offers for each preset (its `formats.rs`),
# which are also the ones poke-env players are created with to play them.
SHOWDOWN_FORMATS = {
    "championsvgc": _CURRENT["vgc"],
    "championsbss": _CURRENT["bss"],
    "gen9vgc": "gen9vgc2025regi",
    "gen9ou": "gen9ou",
    "gen9randombattle": "gen9randombattle",
    "gen9randomdoublesbattle": "gen9randomdoublesbattle",
    "gen9singles": "gen9customgame",
    "gen9doubles": "gen9doublescustomgame",
}

_BY_SHOWDOWN = {v: k for k, v in SHOWDOWN_FORMATS.items()}

# The Champions regulations' VGC and BSS Showdown ids, which are also
# pikapro format ids (that regulation's presets).
_REGULATION_IDS = frozenset(r[k] for r in pikapro.regulations() for k in ("vgc", "bss"))


def showdown_format(format: str) -> str:
    """The Showdown format id poke-env players use for a pikapro format
    (``"championsvgc"`` -> the current regulation's,
    ``"gen9championsvgc2026regmd"``). A Showdown id is returned unchanged."""
    if format in SHOWDOWN_FORMATS:
        return SHOWDOWN_FORMATS[format]
    if format in _BY_SHOWDOWN or format in _REGULATION_IDS:
        return format
    raise ValueError(
        f"unknown format {format!r}: expected one of {sorted(SHOWDOWN_FORMATS)} or {sorted(_REGULATION_IDS)}"
    )


def pikapro_format(format: str) -> str:
    """The pikapro format for a pikapro or Showdown format id (a Champions
    regulation's Showdown id is its own pikapro format)."""
    if format in SHOWDOWN_FORMATS:
        return format
    if format in _BY_SHOWDOWN:
        return _BY_SHOWDOWN[format]
    if format in _REGULATION_IDS:
        return format
    raise ValueError(
        f"unknown format {format!r}: expected one of {sorted(SHOWDOWN_FORMATS)}, {sorted(_BY_SHOWDOWN)} "
        f"or {sorted(_REGULATION_IDS)}"
    )


@lru_cache(maxsize=None)
def is_doubles(format: str) -> bool:
    """Whether a pikapro or Showdown format id is played in doubles: its
    action space has two active slots per side."""
    return pikapro.ActionSpace(pikapro_format(format)).active == 2
