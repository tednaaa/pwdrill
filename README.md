# pwdrill

Practice passwords with spaced repetition.

## Install

### macOS

```sh
brew tap tednaaa/pwdrill https://github.com/tednaaa/pwdrill
brew install pwdrill
```

Upgrade with `brew upgrade pwdrill`.

### Linux

No package yet: on NixOS I build it in my own configuration.

## Waybar

A module that shows how many passwords are due, hides when none are, and opens the practice in a terminal window on click:

```jsonc
"custom/pwdrill": {
  "exec": "pwdrill watch --format waybar",
  "return-type": "json",
  "hide-empty-text": true,
  "format": "🔑 {}",
  "on-click": "footclient --no-wait --app-id=pwdrill pwdrill drill --wait",
},
```

Add `"custom/pwdrill"` to one of the bar's module lists. The click requires a running `foot --server`. The `pwdrill` app id lets a window rule make it float.

## SwiftBar

A macOS menu bar item with the count of due passwords. Its menu practices and adds passwords in system dialogs, no terminal needed.

```sh
brew install --cask swiftbar
ln -s "$(brew --prefix pwdrill)/share/pwdrill/pwdrill.sh" <SwiftBar plugin folder>
```

SwiftBar asks for the plugin folder on first launch. Restart SwiftBar after `brew upgrade pwdrill`.
