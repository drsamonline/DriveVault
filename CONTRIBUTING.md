# Contributing to DriveVault Smart Rescue

## Quality Gates
```powershell
cd cli
cargo test
cargo clippy --all-targets -- -D warnings
cd ..\gui
python -m pytest -v
cd ..
node --check gui\static\app.js
python docs\check_docs.py
```
