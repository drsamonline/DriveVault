# Privacy Policy (`DriveVault Smart Rescue`)

DriveVault Smart Rescue is an offline local storage utility.

- **Zero network activity:** Neither `drivevault.exe` nor `DriveVault_GUI.exe` opens outbound connections or uploads file listings, file hashes, or SMART drive telemetry.
- **Local storage:** Undo ledgers and location maps are saved under `%LOCALAPPDATA%\DriveVault\Ledgers\Run_<timestamp>\` only when executing live `organize --apply` operations, and can be deleted cleanly anytime (`Remove-Item -Recurse "$env:LOCALAPPDATA\DriveVault"`).
