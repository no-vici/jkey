<p align="center">
  <img src="assets/jkey.svg" width="96" alt="jkey logo">
</p>

<h1 align="center">jkey</h1>

Zero-bloat, fast frecency directory jumper for **Zsh** and **Fish**, written in pure Rust with zero external dependencies.

## Features

- **Pure Rust, Zero Dependencies**: Single static binary, instant startup.
- **Zoxide-style Frecency**: Combines frequency and time decay (`4x` < 1h, `2x` < 1d, `0.5x` < 1w, `0.25x` older).
- **Smart Keyword Matching**: Right-to-left multi-keyword matching, requiring the final keyword to match the directory basename.
- **Zsh & Fish Support**: `j` to jump, `ji` for interactive `fzf` selection.
- **Easy Migration**: `jkey import <file>` imports from `zoxide` (`db.zo`), `zsh-z` (`~/.z`), or TSV.

## Installation

### macOS (Homebrew)

```sh
brew tap no-vici/jkey https://github.com/no-vici/jkey
brew install jkey
# or via Cask (universal macOS DMG):
brew install --cask jkey
```

### Arch Based Distros (`makepkg`)

```sh
git clone https://github.com/no-vici/jkey.git
cd jkey
./scripts/arch-install.sh
```

### From Source (Cargo)

```sh
cargo install --path .
```

## Shell Setup

### Zsh (`~/.zshrc`)

```zsh
eval "$(jkey init zsh)"
```

### Fish (`~/.config/fish/config.fish`)

```fish
jkey init fish | source
```

## License

GPL-3.0
