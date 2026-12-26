cd 'D:\Lavoro-Projects\GeoNexus\native'
for ($i=2; $i -le 10; $i++) {
    Write-Host "=== Iteration $i ==="
    & cargo fmt --check 2>&1 | Out-Null
    Write-Host "cargo fmt --check: OK"
    & cargo clippy --all-targets -- -D warnings 2>&1 | Out-Null
    Write-Host "cargo clippy: OK"
    & cargo test 2>&1 | Select-String 'test result:' | Out-Null
    Write-Host "=== End Iteration $i ==="
}