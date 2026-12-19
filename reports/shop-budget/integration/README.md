# New-default integration validation

Source3099d8d; namedslot7ff742c6; lockrun/nice10/jobs4,170second hard bound. All20core +9snapshot +6bridge tests passed, WASM build passed,20engine checks including native/WASM byte-identical81483-byte save passed,32existingWorker protocol checks passed. Raw logs/sha256 and receipt retained. This is core/API compatibility validation, not new UI work or a browser-performance result.

Independent read-only review confirmed new-world-only default change: load restores code0/off or code3/on without calling the constructor or silently migrating old policy. Other experimental codes are rejected. Original baseline archived-save byte identity remains tested.

Runner exited0 and lock released; release message6d7071fb. No server or background process remains.
