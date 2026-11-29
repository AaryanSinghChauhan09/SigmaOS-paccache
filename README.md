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

## Usage

```bash
# Keep only the 3 most recent versions of each package
sigmaos-paccache --keep 3

# Remove all uninstalled packages from cache
sigmaos-paccache --uninstalled

# Keep versions of installed packages only
sigmaos-paccache --keepinstalled

# Dry run to see what would be removed
sigmaos-paccache --keep 1 --dry-run

# Verbose output
sigmaos-paccache --keep 2 --verbose
```

## Options

| Option | Description |
|--------|-------------|
| `-r, --keep <num>` | Keep only the most recent NUM versions of each package |
| `-k, --keepinstalled` | Keep versions of installed packages |
| `-u, --uninstalled` | Remove all uninstalled packages from cache |
| `-d, --dry-run` | Show what would be removed without removing |
| `-v, --verbose` | Verbose output |
| `-h, --help` | Show this help |

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) - Pacman wrapper
- [SigmaOS-checkupdates](https://github.com/AaryanSinghChauhan09/SigmaOS-checkupdates) - Check for updates
- [SigmaOS-pacman-contrib](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman-contrib) - pacman-contrib utilities
