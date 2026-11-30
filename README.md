# SigmaOS-paccache

Clean pacman package cache. Removes old package versions while keeping recent ones for rollback. Inspired by Arch Linux `paccache` from `pacman-contrib`.

## Overview

`sigmaos-paccache` cleans the pacman package cache to save disk space. It removes old package versions while keeping recent ones for rollback capability.

## Features

- **Version retention**: Keep only the most recent N versions of each package
- **Uninstalled cleanup**: Remove packages that are no longer installed
- **Dry run mode**: Preview what would be removed
- **Verbose output**: Detailed information about cleanup operations
- **Space reporting**: Show cache size before and after cleanup

## Installation

```bash
./tools-sigmaos.sh install
```

## Commands

`sigmaos-paccache` — Package cache cleaner.

- `clean/keep/move/upgrade`
