# SigmaOS-paccache

Clean pacman package cache. Removes old package versions while keeping recent ones for rollback. Inspired by Arch Linux paccache.

## Overview

`SigmaOS-paccache` — Clean pacman package cache. Removes old package versions while keeping recent ones for rollback. Inspired by Arch Linux paccache. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
