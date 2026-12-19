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

A module that shows how many passwords are due and hides when none are:

```jsonc
"custom/pwdrill": {
  "exec": "pwdrill watch --format waybar",
  "return-type": "json",
  "hide-empty-text": true,
  "format": "🔑 {}",
},
```

Add `"custom/pwdrill"` to one of the bar's module lists.
