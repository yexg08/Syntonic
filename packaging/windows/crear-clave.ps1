# crea la clave que firma las actualizaciones de Syntonic (se ejecuta una sola vez)
# la privada queda en tu carpeta de usuario y en los secretos de GitHub
$ErrorActionPreference = 'Stop'
$repo = 'yexg08/Syntonic'

$openssl = Join-Path $env:ProgramFiles 'Git\usr\bin\openssl.exe'
if (-not (Test-Path $openssl)) { throw "No encuentro openssl en $openssl (viene con Git)" }

$folder = Join-Path $env:USERPROFILE '.syntonic-release'
$key = Join-Path $folder 'update-key.pem'
New-Item -ItemType Directory -Force $folder | Out-Null

# si ya existe se reutiliza (cambiarla dejaria sin actualizaciones a lo instalado)
if (-not (Test-Path $key)) {
    & $openssl genpkey -algorithm ed25519 -out $key
    if ($LASTEXITCODE -ne 0) { throw 'openssl no pudo crear la clave' }
}

$der = Join-Path $folder 'public.der'
& $openssl pkey -in $key -pubout -outform DER -out $der
if ($LASTEXITCODE -ne 0) { throw 'openssl no pudo sacar la clave publica' }
$bytes = [IO.File]::ReadAllBytes($der)
Remove-Item $der
$hex = -join ($bytes[($bytes.Length - 32)..($bytes.Length - 1)] | ForEach-Object { $_.ToString('x2') })
$public = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..\assets\update-public-key.hex'))
[IO.File]::WriteAllText($public, "$hex`n")

# cmd redirige el archivo tal cual (la clave nunca se muestra en pantalla)
cmd /c "gh secret set SYNTONIC_UPDATE_SIGNING_KEY -R $repo < `"$key`""
if ($LASTEXITCODE -ne 0) { throw 'gh no pudo guardar el secreto (revisa con: gh auth status)' }

Write-Host ''
Write-Host "Listo. Clave privada en: $key"
Write-Host 'Guarda una copia en un lugar seguro (por ejemplo Bitwarden).'
Write-Host 'Ahora dile a Claude que ya la creaste.'
