# Date : 01/01/2027
# Build and test using the current UCRT64 toolchain.
$ErrorActionPreference='Stop'
foreach ($tool in 'python','cargo','windres','gcc') {
 if (!(Get-Command $tool -ErrorAction SilentlyContinue)) {throw "Outil requis / Required tool - $tool"}
}
Push-Location $PSScriptRoot
try {
 python -B Tests/build.py
 if ($LASTEXITCODE) {throw 'Compilation ou tests en échec / Build or tests failed'}
} finally { Pop-Location }
