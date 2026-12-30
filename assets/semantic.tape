# The image of the README: the colored report of the `semantic` example.
# Run `mise run screenshot`, which builds the example first.

Set Shell bash
Set FontFamily "JetBrains Mono"
Set FontSize 28
Set Width 1100
Set Height 600
Set Padding 30
Set Theme "Catppuccin Mocha"
Set CursorBlink false

# Settings of whoever runs this must not change the image. The variables of the
# color standards have no effect when empty.
Env NO_COLOR ""
Env FORCE_COLOR ""
Env NO_GRAPHICS "0"
# Unicode drawings.
Env LC_ALL "C.UTF-8"

Type "cargo run --quiet --example semantic"
Enter
Wait+Screen /help:/
Sleep 1s
Screenshot assets/semantic.png
