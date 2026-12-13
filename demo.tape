# treecut demo — high-quality README video
# Render: vhs demo.tape

Output assets/demo.gif
Output assets/demo.mp4

Set Shell "bash"
Set FontSize 20
Set Width 1600
Set Height 1000
Set Padding 28
Set Theme "Catppuccin Mocha"
Set TypingSpeed 28ms
Set PlaybackSpeed 1.0
Set Framerate 30
Set CursorBlink false

Env PATH "/home/deon/dev/github/treecut/target/debug:/home/deon/go/bin:/home/deon/.cargo/bin:/usr/local/bin:/usr/bin:/bin"

Hide
Type "mkdir -p assets && clear"
Enter
Sleep 500ms
Show

Type "# treecut — AST + call-graph context slicing for AI coding agents"
Enter
Sleep 700ms
Type "# Give your LLM only the code it needs (not whole files)."
Enter
Sleep 1200ms

Type "clear"
Enter
Sleep 250ms
Type "# 1) Compressed repo skeleton (signatures, no bodies) + token stats"
Enter
Sleep 350ms
Type "treecut map --depth 2 --max-chars 1200 --stats"
Enter
Sleep 4s

Type "clear"
Enter
Sleep 250ms
Type "# 2) Slice one symbol: definition + cross-file callers"
Enter
Sleep 350ms
Type "treecut slice read_node --max-chars 1400 --stats"
Enter
Sleep 4s

Type "clear"
Enter
Sleep 250ms
Type "# 3) Transitive call graph (depth 2, both directions)"
Enter
Sleep 350ms
Type "treecut slice slice_symbol --depth 2 --direction both --max-chars 1400 --stats"
Enter
Sleep 4.5s

Type "clear"
Enter
Sleep 250ms
Type "# 4) Git-diff blast radius: changed symbols + impacted callers"
Enter
Sleep 350ms
Type "treecut diff-slice --base HEAD~1 --max-chars 1400 --stats"
Enter
Sleep 5s

Type "# Local-first. 12 languages. SQLite-cached. MCP + CLI."
Enter
Sleep 2s
