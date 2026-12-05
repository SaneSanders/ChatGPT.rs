# Records assets/demo.gif and assets/agi.png. Run from the repo root: vhs assets/demo.tape

Output assets/demo.gif

Set Shell "bash"
Set FontSize 20
Set Width 1280
Set Height 720
Set Padding 32
Set Theme "Catppuccin Mocha"
Set WindowBar Colorful
Set BorderRadius 12
Set TypingSpeed 55ms

Hide
Type "unset OPENAI_API_KEY LLM_API_KEY LLM_MODEL NO_COLOR; cargo build -q --release; clear" Enter
Sleep 2s
Show

Type "cargo run -q --release" Sleep 400ms Enter
Sleep 1.2s
Type "am I a genius?" Sleep 300ms Enter
Sleep 2.8s
Type "when AGI?" Sleep 300ms Enter
Sleep 2.8s
Type "/exit" Enter
Sleep 600ms

Hide
Type "clear" Enter
Show

Type "cargo run --features agi" Sleep 400ms Enter
Sleep 3s
Screenshot assets/agi.png
Sleep 4s
