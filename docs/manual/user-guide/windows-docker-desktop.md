← Previous: [Web and Docker deployment](11-web-and-docker.md) · [Manual index](../README.md) · Next: [AI agents over MCP](12-ai-agents.md) →

# Windows: Docker Desktop from download to first project

**Goal:** run the KNXBench browser workbench locally on your Windows PC, with
saved projects and settings that survive container replacement. No Git checkout,
Linux terminal or KNX hardware is needed. This guide uses the published
**Alpha 23** Linux image and Windows PowerShell **5.1** (also works with newer
PowerShell). Windows installation/runtime and Windows KNX bus networking have
**not been verified by KNXBench**; these instructions combine vendor guidance
with the server's documented behaviour. [Sources and evidence boundary](../../research/2026-11-23-windows-docker-desktop.md).

The steps below publish HTTPS only to **127.0.0.1**, so only this PC can open the
workbench. You need no incoming firewall rule, router port forwarding or internet
exposure. There is one shared KNXBench password, not separate user accounts.

## 1. Check your PC and download Docker Desktop

1. Open **Settings → System → About**. Check Windows edition, version and
   **System type**. This guide's simplest route is a supported **Windows 11,
   64-bit x86 PC**. Docker lists Windows 11 23H2/build 22631 or later for its
   WSL 2 backend, but also requires a Windows version still in Microsoft's
   servicing timeline: the build number alone is not sufficient. Check the
   current [Docker Windows requirements](https://docs.docker.com/desktop/setup/install/windows-install/#system-requirements)
   for your edition before continuing. Do not treat Microsoft's older minimum
   for installing WSL as Docker Desktop's support promise. Windows Server is
   not supported by Docker Desktop.
2. Check that the PC has at least **8 GB RAM**, a 64-bit processor with SLAT,
   and hardware virtualization enabled. **Task Manager → Performance → CPU**
   shows whether virtualization is enabled. If disabled, follow your PC vendor's
   BIOS/UEFI instructions or ask your administrator. Do not guess firmware settings.
3. Open the official [Docker Desktop for Windows download page](https://docs.docker.com/desktop/setup/install/windows-install/).
   Choose **x86_64** for an Intel/AMD 64-bit PC. Windows-on-Arm uses a different
   download, currently labelled **Early Access** by Docker. The available
   `linux/arm64` KNXBench image does not establish Windows-on-Arm verification.
4. Review Docker's linked subscription terms before installation. Docker Desktop
   has its own licence conditions; KNXBench's licence does not replace them.

## 2. Install or update WSL 2, then restart Windows

WSL 2 is the Linux engine underneath this setup. You will still enter Docker
commands in **Windows PowerShell**, not in Ubuntu.

Open Start, type **Windows PowerShell**, right-click it and select **Run as
administrator**. In that administrator window, check:

```powershell
wsl --version
```

If WSL is absent, enter:

```powershell
wsl --install
```

Wait for installation to finish, then **restart Windows** as Microsoft directs.
The default command also installs Ubuntu. If Ubuntu asks for a Linux username
and password on its first launch, complete that setup; these are separate from
Windows and the KNXBench password. Docker commands from Windows do not require
a particular Linux distribution or its WSL integration to be enabled.

If WSL is already installed, or after the restart, open administrator PowerShell
again and enter:

```powershell
wsl --update
wsl --version
wsl --status
```

Expect WSL **2.1.5 or later**, preferably current. Restart again if requested.
An old inbox WSL that prints no version details needs updating. If any command
fails, resolve it using [Microsoft's WSL installation guide](https://learn.microsoft.com/en-us/windows/wsl/install)
and [Docker's WSL backend guide](https://docs.docker.com/desktop/features/wsl/)
before continuing. Close the administrator window afterwards.

## 3. Install and start Docker Desktop

1. Run the downloaded **Docker Desktop Installer.exe**. Follow the installation
   wizard; per-user/all-users choices and administrator requirements depend on
   the current installer and your organisation's policy.
2. Select **Use WSL 2 instead of Hyper-V** when offered, or choose the **WSL 2**
   backend in newer installers. Restart Windows if requested.
3. Open **Docker Desktop** from Start. Installation alone does not start it.
   Review/accept its terms if appropriate, complete onboarding and wait until
   the engine is running.
4. In Docker Desktop **Settings → General**, enable **Use WSL 2 based engine**
   if the option is shown. On WSL-only systems it may already be selected and
   hidden. Apply/restart if requested.
5. Use **Linux containers**. If the tray menu offers **Switch to Linux
   containers…**, select it. If it offers **Switch to Windows containers…**,
   you are already in the right mode. KNXBench is a Linux image.

Open a **normal, non-administrator Windows PowerShell window**. All remaining
commands in this guide go there, from any directory, unless stated otherwise.
Keep that window open: later steps reuse its variables and function.

```powershell
docker version
if ($LASTEXITCODE -ne 0) { throw 'Start Docker Desktop and resolve the engine error first.' }
$EngineOS = docker info --format '{{.OSType}}'
if ($LASTEXITCODE -ne 0 -or $EngineOS -ne 'linux') { throw 'A running Linux Docker engine is required.' }
```

Expect both **Client** and **Server** sections from `docker version`, and no
error from the Linux-engine check. If `docker` is unknown, reopen PowerShell
following installation. Do not continue with a missing Server section.

## 4. Download the image and choose your login password

In the same normal PowerShell window:

```powershell
$Image = 'knxbench/knxbench-server:0.1.0-alpha.23'
docker pull $Image
if ($LASTEXITCODE -ne 0) { throw 'Image download failed; stop here.' }
```

Expect a successful download or an up-to-date image message. This pins Alpha 23;
`latest` instead follows published releases including alphas, not repository
`main`. No container has been replaced by a pull.

The following block asks for your password with masked input, sends it through
standard input to a temporary offline helper, and keeps only the resulting hash
for container configuration. Choose a unique password of at least 12 characters
and keep it in your password manager. Do not enter a literal password in a command.

```powershell
$SecurePassword = Read-Host 'Choose your KNXBench password' -AsSecureString
$PreviousEncoding = $OutputEncoding
try {
    $OutputEncoding = New-Object System.Text.UTF8Encoding($false)
    $PlainPassword = [System.Net.NetworkCredential]::new('', $SecurePassword).Password
    if ($PlainPassword.Length -lt 12) { throw 'Choose at least 12 characters.' }
    $PasswordHash = $PlainPassword | docker run --rm -i --network none $Image --hash-password
    if ($LASTEXITCODE -ne 0) { throw 'Password hashing failed; stop here.' }
    if ($PasswordHash -notmatch '^\$pbkdf2-sha256\$i=600000\$[A-Za-z0-9+/]+\$[A-Za-z0-9+/]+$') {
        throw 'Unexpected password hash; stop here.'
    }
}
finally {
    $PlainPassword = $null
    $SecurePassword = $null
    $OutputEncoding = $PreviousEncoding
}
```

Expect the prompt and then no error. The plaintext briefly exists in process
memory, but is not placed in command history, Docker arguments or the server's
environment. UTF-8 output preserves non-ASCII passwords in PowerShell 5.1.
The helper exits and is removed automatically. Treat the hash as sensitive too:
Docker administrators can inspect it. PowerShell does not re-expand `$` inside
`$PasswordHash`; **do not double its dollar signs** for these `docker run`
commands. Compose has different escaping rules.

## 5. Create persistent storage and the container

The next commands are for a **new installation**. If `knxbench` or either named
volume already exists, stop and inspect your existing installation first
(`docker ps -a` and `docker volume ls`). Do not attach unfamiliar data or remove
an existing container to make this example work.

In the same PowerShell window, create both named volumes:

```powershell
docker volume create knxbench-data
if ($LASTEXITCODE -ne 0) { throw 'Data volume creation failed.' }
docker volume create knxbench-config
if ($LASTEXITCODE -ne 0) { throw 'Config volume creation failed.' }
```

Expect the two volume names. Define this function by copying the complete block
into the same window. It keeps the creation options in one place for updates:

```powershell
function New-KnxbenchContainer {
    param([string]$SelectedImage, [string]$LoginHash)
    if ([string]::IsNullOrWhiteSpace($LoginHash)) { throw 'A login hash is required.' }
    $RunArguments = @(
        'run', '-d', '--name', 'knxbench', '--hostname', 'knxbench',
        '--restart', 'unless-stopped',
        '--publish', '127.0.0.1:8484:8484',
        '--env', 'KNX_PORT=8484',
        '--env', "KNX_AUTH_PASSWORD_HASH=$LoginHash",
        '--mount', 'type=volume,source=knxbench-data,target=/data',
        '--mount', 'type=volume,source=knxbench-config,target=/config',
        $SelectedImage
    )
    docker @RunArguments
    if ($LASTEXITCODE -ne 0) { throw 'Container creation failed; inspect the error before retrying.' }
}
New-KnxbenchContainer -SelectedImage $Image -LoginHash $PasswordHash
$PasswordHash = $null
```

Expect a long container ID. `--hostname knxbench` keeps the generated TLS names
stable across replacement. Authentication is required even with loopback-only
publishing: without it, KNXBench binds **inside the container** to its own
loopback address, which the published port cannot reach.

`127.0.0.1:8484:8484` means Windows loopback port **8484** forwards to container
port **8484**. If the Windows port is occupied, change only the first number to
`127.0.0.1:8485:8484` in the function and open port 8485. Keep internal
`KNX_PORT=8484` and the last mapping number unchanged. Use that modified function
for every later recreation too.

## 6. Open HTTPS, check the certificate and save a project

In PowerShell:

```powershell
docker ps --filter name=knxbench
docker logs knxbench
```

Expect the container to be running and a startup line with
`https://0.0.0.0:8484`, plus a **SHA-256 certificate fingerprint**. That is the
container listener; the Windows mapping still restricts access to this PC.
Open **https://127.0.0.1:8484** in your Windows browser. A self-signed certificate
warning is expected. Open the browser's certificate details and compare its
SHA-256 fingerprint with the startup log **before** accepting the exception for
this local address. Stop if they differ; do not disable browser certificate checks
globally. Then sign in with the password you chose.

Create a fictional project with **New project…**, save it as `.knxdb`, close and
reopen it from KNXBench's file picker. [First start](../getting-started/06-first-start.md)
walks through that workflow. Importing a Windows `.knxproj` in the browser uploads
a copy to the server; a server save goes into `/data`, not automatically into
Windows Downloads. Download/export a separate copy when needed.

## 7. Understand storage and day-to-day starting

| Location | What is kept there |
| --- | --- |
| `knxbench-data` mounted at `/data` | Saved/uploaded projects, product database, app data and `.knxbench-tls` certificate/private key |
| `knxbench-config` mounted at `/config` | Configuration-root secrets, including the separate Reko encryption key (published since Alpha 23) |

These are **Docker-managed Linux volumes inside Docker Desktop's storage**, not
folders next to your PowerShell prompt or in Windows Documents. Inspect them in
Docker Desktop or with `docker volume inspect knxbench-data knxbench-config`.
Do not edit Docker's virtual disk or application database files directly. Removing
a container keeps named volumes; resetting/uninstalling Docker Desktop or deleting
volumes can lose them. Keep backups outside Docker Desktop.

Always reuse **both** volumes and the hostname on replacement, including when
using Reko later. Its encrypted account is in `/data`, its matching key in
`/config`; retaining only one is insufficient. See [key handling and recovery](11-web-and-docker.md#reko-configuration-and-key-persistence).

Save and finish active work first. Enter one of these in normal PowerShell:

```powershell
docker stop -t 130 knxbench
```

Expect `knxbench`. To start that same stopped container again:

```powershell
docker start knxbench
```

Expect `knxbench` again. To restart it without replacing the image:

```powershell
docker restart -t 130 knxbench
```

The restart policy acts only while Docker's engine runs. After restarting Windows,
**sign in and start Docker Desktop**, or enable its **Start Docker Desktop when
you sign in** preference. Wait for the engine; a deliberately stopped container
still needs `docker start knxbench`. This is not an unattended Windows service
or a promise of startup before login.

### Named volumes or a Windows folder

This guide stores KNXBench in named volumes on purpose. Some existing
installations instead bind-mount a Windows folder (a drive-letter path) at
`/data` and sometimes `/config`. Docker documents named volumes as the preferred
way to persist container data. For Docker Desktop with WSL 2, Docker and
Microsoft both recommend keeping files that Linux containers work on in the Linux
filesystem rather than on the Windows filesystem, which they describe as slower
to access from Linux. Sources and retrieval dates are in the
[storage research note](../../research/wp52-docker-storage-sqlite.md).

One reporter observed about **3 minutes** with a Windows bind mount versus about
**7 seconds** with a named volume for a 240 MB database, and roughly 28 MB/s
versus 2.7 GB/s. That is a single attributed observation on one machine. The
KNXBench project has not reproduced or measured it, its cause is not established,
and it is no promise of any speed on your PC. It does not show that Docker,
SQLite or KNXBench is slow in general.

What you give up with named volumes: their files are not a normal Windows folder.
Do not edit them through Docker's virtual disk; make copies with step 8 instead.
To move an existing Windows-folder installation, follow
[Move an existing Windows-folder installation to named volumes](#move-an-existing-windows-folder-installation-to-named-volumes).
A new installation from step 5 already uses named volumes and needs nothing more.

## 8. Back up and restore both storage locations

Save your projects and stop normally with `docker stop -t 130 knxbench`. Check
that it succeeds before copying anything; keep it stopped throughout both backups.
This produces a consistent pair without live database writes. In the same
PowerShell window, choose a new dated backup folder under your Windows profile:

```powershell
$BackupRoot = Join-Path $env:USERPROFILE ('KNXBench-backup-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
$BackupData = Join-Path $BackupRoot 'data'
$BackupConfig = Join-Path $BackupRoot 'config'
New-Item -ItemType Directory -Path $BackupData, $BackupConfig -ErrorAction Stop | Out-Null
docker run --rm --network none --mount type=volume,source=knxbench-data,target=/source,readonly --mount "type=bind,source=$BackupData,target=/backup" --entrypoint tar $Image -czf /backup/data.tar.gz -C /source .
if ($LASTEXITCODE -ne 0) { throw 'Data backup failed; keep the server stopped.' }
docker run --rm --network none --mount type=volume,source=knxbench-config,target=/source,readonly --mount "type=bind,source=$BackupConfig,target=/backup" --entrypoint tar $Image -czf /backup/config.tar.gz -C /source .
if ($LASTEXITCODE -ne 0) { throw 'Config backup failed; keep the server stopped.' }
Write-Host "Backups saved under $BackupRoot"
```

Expect two archives in the displayed Windows folder. Keep an independent copy
outside Docker Desktop. Restrict access to the backup folders; store the config
archive separately from the data archive, recording that they are a matching pair.
Anyone obtaining both can decrypt saved Reko credentials. The data archive also
contains the HTTPS private key; never post either archive in an issue. These
archives do not contain the Docker login hash/runtime options: keep your password
in a password manager and privately record image tag, hostname and any modified
creation options. Restart with `docker start knxbench` after successful backup.

**Restore:** keep KNXBench stopped. Use empty new volumes so a restore never mixes
old and new databases. In normal PowerShell, set `$BackupData` and `$BackupConfig`
to the respective Windows folders containing your retained archives, and `$Image`
to the image tag that created that backup (pull it successfully first). Enter:

```powershell
docker volume create knxbench-restored-data
if ($LASTEXITCODE -ne 0) { throw 'Restore data volume creation failed.' }
docker volume create knxbench-restored-config
if ($LASTEXITCODE -ne 0) { throw 'Restore config volume creation failed.' }
docker run --rm --network none --mount type=volume,source=knxbench-restored-data,target=/restore --mount "type=bind,source=$BackupData,target=/backup,readonly" --entrypoint tar $Image -xzpf /backup/data.tar.gz -C /restore
if ($LASTEXITCODE -ne 0) { throw 'Data restore failed; do not start KNXBench.' }
docker run --rm --network none --mount type=volume,source=knxbench-restored-config,target=/restore --mount "type=bind,source=$BackupConfig,target=/backup,readonly" --entrypoint tar $Image -xzpf /backup/config.tar.gz -C /restore
if ($LASTEXITCODE -ne 0) { throw 'Config restore failed; do not start KNXBench.' }
```

Choose unused restore-volume names if those names already exist. The tar archives
retain Linux modes, including key permissions. Preserve the originals. Remove only
the stopped `knxbench` container with `docker rm knxbench` (never `-v`), then
repeat the password-hash step and the creation function, changing its two volume
sources to `knxbench-restored-data` and `knxbench-restored-config`. Keep the same
hostname, port and other settings. Verify HTTPS fingerprint, login, saved projects,
products and Reko credential status before retiring any original storage. This
file restore procedure has no Windows runtime verification yet.

## 9. Update by recreating safely

A pull or restart does not replace a running container's image. Read the target
release notes first. **Alpha 23 migrates project schema 21 → 22 and product database
33 → 34; Alpha 22 and older refuse the upgraded files.** Returning requires the
matching pre-upgrade backups, not just an older image.

This recipe applies to the installation created above. If you changed the function
or added TLS/environment/mount options, preserve those options; inspect with
`docker inspect knxbench` privately (its output includes the password hash).
For installations with different options, do not apply the defaults over them.

In normal PowerShell, keep/re-enter the `New-KnxbenchContainer` function from
step 5 with your actual settings. Choose a published target tag in `$NewImage`:

```powershell
$NewImage = 'knxbench/knxbench-server:0.1.0-alpha.23'
docker pull $NewImage
if ($LASTEXITCODE -ne 0) { throw 'Pull failed; leave the existing container in place.' }
$Existing = docker inspect knxbench | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Cannot read existing configuration; stop here.' }
$HashEntry = @($Existing[0].Config.Env | Where-Object { $_ -like 'KNX_AUTH_PASSWORD_HASH=*' })
if ($HashEntry.Count -ne 1) { throw 'Expected one configured login hash; stop here.' }
$PasswordHash = $HashEntry[0].Substring('KNX_AUTH_PASSWORD_HASH='.Length)
if ([string]::IsNullOrWhiteSpace($PasswordHash)) { throw 'Missing login hash; stop here.' }
```

The successful pull and inspection leave the existing server in place. Now save
and finish work, then perform step 8's **stopped, independent backup of both
volumes** before proceeding. Do not continue if either archive fails. In the same
window, with the server still stopped and the same function/settings:

```powershell
docker rm knxbench
if ($LASTEXITCODE -ne 0) { throw 'Removal failed; stop here.' }
New-KnxbenchContainer -SelectedImage $NewImage -LoginHash $PasswordHash
$PasswordHash = $null
$Image = $NewImage
```

Check logs, fingerprint, login and reopening the saved project as in step 6.
If creation/startup fails after removal, the service remains unavailable until you
correct the error or restore a backup. There is **no automatic rollback**, and
reinstalling an older image cannot undo file migrations. Keep the backup pair.

**Remove KNXBench:** after a successful independent backup, stop with
`docker stop -t 130 knxbench`, check success, then `docker rm knxbench`.
This retains both named volumes. Do not use `docker rm -v`, `docker compose down
-v`, volume deletion or prune as an update/removal shortcut. Delete stored data
only as a separate deliberate decision after verifying your backups.

### Move an existing Windows-folder installation to named volumes

This is for an **existing** container that bind-mounts Windows folders at both
`/data` and `/config`. It copies both into new named volumes and recreates the
container with the **same image and settings**. It is not an update: do not pull
or change the image during the move. The original folders and container stay
untouched as your way back. **The KNXBench project ran this procedure once, end to end, on a
single disposable Windows 11 machine with Docker Desktop 29.10.1 (WSL 2 backend)
and fictional data. That is one run, not a guarantee for your setup; performance, Windows Home
and Docker updates were not tested.** Names such as
`C:\KNXBench\data` and `knxbench-migrated-data` are fictional examples;
substitute your own consistently. The recipe assumes the container is named
`knxbench`. [Sources and limits](../../research/wp52-docker-storage-sqlite.md).

Use one normal PowerShell window for all seven steps; later steps reuse its
variables. `$ErrorActionPreference = 'Stop'` stops on PowerShell errors, but
Windows PowerShell 5.1 does not stop when `docker` fails, so every `docker`
line keeps its own `$LASTEXITCODE` check.

**1. Inventory privately.** Do not paste this output into issues or chats.

```powershell
$ErrorActionPreference = 'Stop'
$Existing = docker inspect knxbench | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect knxbench; stop here.' }
$OriginalImageId = $Existing[0].Image
$Existing[0].Config.Image
$OriginalImageId
$Existing[0].Config.Hostname
$Existing[0].HostConfig.PortBindings | ConvertTo-Json -Depth 5
$Existing[0].HostConfig.RestartPolicy.Name
$Existing[0].HostConfig.Binds
$Existing[0].HostConfig.Mounts | Select-Object Type, Source, Target, ReadOnly | Format-Table -AutoSize
$Existing[0].Mounts | Select-Object Type, Source, Destination, Name, RW | Format-Table -AutoSize
$Existing[0].Config.Env | ForEach-Object { ($_ -split '=', 2)[0] }
```

Record privately: image tag and image ID, hostname, port bindings, restart
policy, environment variable names (the last line prints names only, not
values), every mount and any other option you set at creation. `$OriginalImageId`
pins the exact local image even if the tag was `latest`. `/data` and `/config`
must both be of type `bind` with a Windows folder you can identify with
certainty; Docker may display it differently from how it was typed. **Stop** if
either is a named volume, missing or unclear, if there are further mounts you
cannot reproduce, or if login uses something other than `KNX_AUTH_PASSWORD_HASH`.
Do not adapt this recipe by guessing.

**2. Stop every writer and keep it stopped.** Save and finish work, then:

```powershell
docker stop -t 130 knxbench
if ($LASTEXITCODE -ne 0) { throw 'Stop failed; do not copy anything.' }
$Running = docker inspect --format '{{.State.Running}}' knxbench
if ($LASTEXITCODE -ne 0 -or $Running -ne 'false') { throw 'knxbench is still running; stop here.' }
docker update --restart no knxbench
if ($LASTEXITCODE -ne 0) { throw 'Could not disable automatic restart; stop here.' }
```

The last command keeps a Docker or PC restart from starting the container while
you copy; rollback may restore the recorded policy with
`docker update --restart <recorded policy> knxbench`.

Also close anything else that may write into these folders: another container
using them (check `docker ps`), database viewers, sync or backup tools. KNXBench
keeps SQLite databases there; SQLite may keep `-wal`, `-shm` or `-journal` files
next to a database, and copying while a writer is active can produce an
inconsistent copy. Copy whole folders including hidden files. Never pick out,
delete or rename journal/WAL files and do not change database settings.

**3. Back up both originals as a pair.** These are step 8's commands with the
Windows folders as read-only sources and the original image as helper. Set the
two folders from your inventory first:

```powershell
$SourceData = 'C:\KNXBench\data'      # fictional example: your /data folder
$SourceConfig = 'C:\KNXBench\config'  # fictional example: your /config folder
foreach ($Folder in @($SourceData, $SourceConfig)) {
    if (-not (Test-Path -LiteralPath $Folder -PathType Container)) { throw "Missing source folder: $Folder" }
    if (-not (Get-ChildItem -LiteralPath $Folder -Force | Select-Object -First 1)) { throw "Empty source folder: $Folder" }
    if ($Folder -match ',') { throw "Folder names with commas are not supported here: $Folder" }
}
$Existing[0].Mounts | Select-Object Destination, Source | Format-Table | Out-String | Write-Host
Write-Host "SourceData   = $SourceData (must be the Source shown for /data)"
Write-Host "SourceConfig = $SourceConfig (must be the Source shown for /config)"
if ((Read-Host 'Type YES if both match the table above') -cne 'YES') { throw 'Sources not confirmed; stop here.' }
$SourceData = (Resolve-Path -LiteralPath $SourceData).ProviderPath.TrimEnd('\')
$SourceConfig = (Resolve-Path -LiteralPath $SourceConfig).ProviderPath.TrimEnd('\')
if ($SourceData -eq $SourceConfig -or
    $SourceData.StartsWith($SourceConfig + '\', 'OrdinalIgnoreCase') -or
    $SourceConfig.StartsWith($SourceData + '\', 'OrdinalIgnoreCase')) {
    throw 'Data and config sources are the same or nested; stop here.'
}
$BackupRoot = Join-Path $env:USERPROFILE ('KNXBench-migration-backup-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
foreach ($Folder in @($SourceData, $SourceConfig)) {
    if ($BackupRoot.StartsWith($Folder + '\', 'OrdinalIgnoreCase')) { throw 'Backup would land inside a source; stop here.' }
}
$BackupData = Join-Path $BackupRoot 'data'
$BackupConfig = Join-Path $BackupRoot 'config'
New-Item -ItemType Directory -Path $BackupData, $BackupConfig | Out-Null
docker run --rm --network none --mount "type=bind,source=$SourceData,target=/source,readonly" --mount "type=bind,source=$BackupData,target=/backup" --entrypoint tar $OriginalImageId -czf /backup/data.tar.gz -C /source .
if ($LASTEXITCODE -ne 0) { throw 'Data backup failed; keep the server stopped.' }
docker run --rm --network none --mount "type=bind,source=$SourceConfig,target=/source,readonly" --mount "type=bind,source=$BackupConfig,target=/backup" --entrypoint tar $OriginalImageId -czf /backup/config.tar.gz -C /source .
if ($LASTEXITCODE -ne 0) { throw 'Config backup failed; keep the server stopped.' }
docker run --rm --network none --mount "type=bind,source=$BackupData,target=/backup,readonly" --entrypoint tar $OriginalImageId -tzf /backup/data.tar.gz | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Data archive is unreadable; stop here.' }
docker run --rm --network none --mount "type=bind,source=$BackupConfig,target=/backup,readonly" --entrypoint tar $OriginalImageId -tzf /backup/config.tar.gz | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Config archive is unreadable; stop here.' }
Write-Host "Backup pair saved under $BackupRoot"
```

The last two commands only prove the archives are readable; step 8's restore into
disposable volumes is the full restore test. Protect and store the pair as step 8
describes. If any check fails, stop: nothing has been changed yet.

**4. Create empty destinations and copy.** Choose two volume names that do not
exist yet:

```powershell
$DestData = 'knxbench-migrated-data'
$DestConfig = 'knxbench-migrated-config'
if ($DestData -eq $DestConfig) { throw 'Destination names must differ.' }
$KnownVolumes = @(docker volume ls --quiet)
if ($LASTEXITCODE -ne 0) { throw 'Cannot list volumes; stop here.' }
foreach ($Volume in @($DestData, $DestConfig)) {
    if ($KnownVolumes -contains $Volume) { throw "Volume $Volume already exists; choose an unused name." }
}
foreach ($Volume in @($DestData, $DestConfig)) {
    docker volume create $Volume | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Creating $Volume failed." }
    docker volume inspect $Volume | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "Volume $Volume is not available." }
    $Content = docker run --rm --network none --mount "type=volume,source=$Volume,target=/dest,readonly" --entrypoint ls $OriginalImageId -A /dest
    if ($LASTEXITCODE -ne 0 -or $Content) { throw "Volume $Volume is not empty or cannot be checked; stop here." }
}
docker run --rm --network none --mount "type=bind,source=$SourceData,target=/source,readonly" --mount "type=volume,source=$DestData,target=/dest" --entrypoint cp $OriginalImageId -a /source/. /dest/
if ($LASTEXITCODE -ne 0) { throw 'Data copy failed; keep knxbench stopped and the originals untouched.' }
docker run --rm --network none --mount "type=bind,source=$SourceConfig,target=/source,readonly" --mount "type=volume,source=$DestConfig,target=/dest" --entrypoint cp $OriginalImageId -a /source/. /dest/
if ($LASTEXITCODE -ne 0) { throw 'Config copy failed; keep knxbench stopped and the originals untouched.' }
docker run --rm --network none --mount "type=bind,source=$SourceData,target=/source,readonly" --mount "type=volume,source=$DestData,target=/dest,readonly" --entrypoint diff $OriginalImageId -r /source /dest
if ($LASTEXITCODE -ne 0) { throw 'Data copy differs from its source; stop here.' }
docker run --rm --network none --mount "type=bind,source=$SourceConfig,target=/source,readonly" --mount "type=volume,source=$DestConfig,target=/dest,readonly" --entrypoint diff $OriginalImageId -r /source /dest
if ($LASTEXITCODE -ne 0) { throw 'Config copy differs from its source; stop here.' }
```

**Container side:** in each `docker run` line, everything after
`$OriginalImageId` runs **inside the Linux helper container**, not in
PowerShell: `ls -A /dest`, `cp -a /source/. /dest/`, `diff -r /source /dest` and
the `tar` commands. `/source`, `/dest` and `/backup` exist only inside that
helper. The helper is the same KNXBench image, pinned by ID, so no extra image is
downloaded; `--network none` keeps it offline, and every source is mounted
read-only. `diff -r` compares file contents, not permissions. File permissions of
a Windows folder are presented by Docker Desktop; KNXBench has not checked which
modes the copy receives, so watch the startup log as in step 6 of the main guide. If a check fails,
leave the new volumes unused and keep the originals. To retry, choose other
volume names: change `$DestData`/`$DestConfig` and the two `--mount` lines in step 5.

**5. Recreate with the same image and settings.** Keep the original container
as rollback by renaming it:

```powershell
$HashEntry = @($Existing[0].Config.Env | Where-Object { $_ -like 'KNX_AUTH_PASSWORD_HASH=*' })
if ($HashEntry.Count -ne 1) { throw 'Expected one configured login hash; stop here.' }
$PasswordHash = $HashEntry[0].Substring('KNX_AUTH_PASSWORD_HASH='.Length)
if ([string]::IsNullOrWhiteSpace($PasswordHash)) { throw 'Missing login hash; stop here.' }
$Existing = $null
docker rename knxbench knxbench-original
if ($LASTEXITCODE -ne 0) { throw 'Rename failed; stop here.' }
```

The original already has restart disabled (step 2), so Docker cannot start it
alongside the new container. Then re-enter step
5's `New-KnxbenchContainer` function with **your recorded** hostname, port
bindings, `KNX_PORT`, restart policy and every other option, changing **only**
its two `--mount` lines to:

```powershell
        '--mount', 'type=volume,source=knxbench-migrated-data,target=/data',
        '--mount', 'type=volume,source=knxbench-migrated-config,target=/config',
```

If you cannot reproduce every recorded option in that function, stop and roll
back (step 7). Otherwise create the container from the exact original image:

```powershell
New-KnxbenchContainer -SelectedImage $OriginalImageId -LoginHash $PasswordHash
$PasswordHash = $null
$Image = $OriginalImageId
```

`$Image` now points to the same image for later step 8 backups. Upgrading
remains a separate, later step 9 decision.

**6. Verify before relying on it.** Check the new mounts and logs:

```powershell
docker inspect --format '{{json .Mounts}}' knxbench
docker logs knxbench
```

Both `/data` and `/config` must show type `volume` with your two new names. Then
check, as in step 6 of the main guide: the HTTPS **fingerprint matches the one you accepted
before** (a new fingerprint means the copied TLS material was not used:
investigate, do not just accept it); the correct password signs in and a wrong
one is refused; your saved projects open; a product you know is in the product
database; config-dependent state such as Reko credential status is as before.
Restart once with `docker restart -t 130 knxbench` and reopen a project.

**7. Roll back if anything is wrong.** Do this before doing new work in the
migrated installation; changes saved there are not in the original folders.
Check `docker ps -a`. If a new `knxbench` exists (running or not), run all lines;
if creation failed and none exists, start at the second `docker rename`:

```powershell
docker stop -t 130 knxbench
if ($LASTEXITCODE -ne 0) { throw 'Stop failed; resolve this before rollback.' }
docker rename knxbench knxbench-migrated
if ($LASTEXITCODE -ne 0) { throw 'Rename failed; stop here.' }
docker update --restart no knxbench-migrated
if ($LASTEXITCODE -ne 0) { throw 'Could not disable restart of the migrated container; stop here.' }
docker rename knxbench-original knxbench
if ($LASTEXITCODE -ne 0) { throw 'Rename failed; stop here.' }
docker start knxbench
if ($LASTEXITCODE -ne 0) { throw 'Original container did not start; inspect docker logs knxbench.' }
```

If `knxbench-migrated` already exists from an earlier attempt, rename that one
first (`docker rename knxbench-migrated knxbench-migrated-old`). The `docker update`
line keeps Docker from starting the migrated container next to the restored
original after a restart. This restarts the untouched original pair with the original image and options.
Restore the recorded restart policy with `docker update` (step 2 disabled it), then verify
login and projects. Keep the migrated volumes for inspection; a failed attempt
never requires deleting or overwriting the original folders or backups.

When the migrated installation has proven itself, you may remove the stopped
`knxbench-original` container with `docker rm knxbench-original` (never `-v`);
this does not touch the Windows folders. This guide never deletes the original
folders or backup archives: retiring them is your separate, deliberate decision.

## 10. Common Windows problems and the KNX networking boundary

| Symptom | What to check |
| --- | --- |
| Docker engine/pipe connection error | Start Docker Desktop and wait for the engine; reopen PowerShell and run step 3's checks |
| WSL version error or virtualization unavailable | Update WSL, reboot when requested, check Task Manager and vendor firmware guidance; ask the administrator on managed PCs |
| Windows image/platform mismatch | Switch Docker Desktop to Linux containers; check the download architecture |
| Name already in use | Inspect `docker ps -a`; use `docker start` for your existing installation rather than creating another |
| Port already allocated | Change only the Windows-side mapping port in the creation function, as in step 5 |
| Browser cannot connect | Check `docker ps`, `docker logs`, Docker Desktop and the exact **https** URL/port; do not open firewall ports to fix local access |
| Login fails after copy/paste | Generate a new hash using step 4; do not paste a hash into an interpolating string or double `$` for `docker run` |
| After reboot the page is unavailable | Sign in, start Docker Desktop, wait for the engine, then start a deliberately stopped container |
| A project/account disappears after recreation | Inspect both mounts; an anonymous or newly created volume is not your previous storage; restore the matching backup pair |
| Gateway search finds nothing | This Windows guide is for file work, not verified live KNX networking |

Docker Desktop runs the Linux container behind a virtualized network. The published
HTTPS port does not publish KNXnet/IP discovery or configure gateway replies.
Docker Desktop **4.34 and later offers opt-in host networking**, but Docker documents
layer-4 TCP/UDP support and no direct host-interface access. That is not evidence
of native Linux multicast behaviour or working KNX discovery/tunnelling. Do not
add `--network host` and assume commissioning will work. No Windows/WSL gateway
or physical bus operation was tested for this guide. Use the documented
[Linux networking route](11-web-and-docker.md#networking) for the established
deployment model; real bus access still requires its own explicit authorization
and hardware-specific validation.

[Manual index](../README.md) · Next: [AI agents over MCP](12-ai-agents.md) →
