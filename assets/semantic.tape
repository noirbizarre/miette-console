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
Env CLICOLOR ""
Env NO_GRAPHICS "0"
# Unicode drawings.
Env LC_ALL "C.UTF-8"

# Only the report: the command is typed out of sight and cleared, and the last
# command keeps the next prompt away. The binary runs without `cargo`, whose
# wrappers may print messages of their own.
Hide
Type "clear; tput civis; ./target/debug/examples/semantic; sleep 60"
Enter
Wait+Screen /help:/
Show
Sleep 1s
# The task crops the empty rows that follow the report.
Screenshot target/screenshot.png
