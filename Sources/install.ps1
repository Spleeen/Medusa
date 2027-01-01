# Date : 01/01/2027
# Déploiement réversible de Medusa pour Windows.
$ErrorActionPreference='Stop'
$env:PSModulePath="$PSHOME\Modules;$env:PSModulePath"
trap {
 $msg=$_.Exception.Message + [Environment]::NewLine + $_.InvocationInfo.PositionMessage
 [Console]::Error.WriteLine($msg)
 exit 1
}
$root=Join-Path $env:LOCALAPPDATA 'Programs\Medusa'
$exe=Join-Path $root 'Medusa.exe'
$startup=[Environment]::GetFolderPath('Startup')
$old=Join-Path $startup 'Méduza.lnk'
$prev=Join-Path $env:LOCALAPPDATA 'Programs\Méduza\Méduza.exe'
$backup=Join-Path $root 'Méduza.lnk'
$link=Join-Path $startup 'Medusa.lnk'
$sh=New-Object -ComObject WScript.Shell
function Stop-CaptureVersion([string]$path){
 $name=[IO.Path]::GetFileNameWithoutExtension($path)
 foreach($p in Get-Process -Name $name -ErrorAction SilentlyContinue){
  if($p.Path -eq $path){
   if(!('MedusaClose' -as [type])){
    Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public static class MedusaClose { [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string t); [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h,out uint p); [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l); }'
   }
   $h=[MedusaClose]::FindWindow('SDC.Capture.Rust.1','Medusa')
   [uint32]$owner=0
   [void][MedusaClose]::GetWindowThreadProcessId($h,[ref]$owner)
   if($owner -ne $p.Id -or ![MedusaClose]::PostMessage($h,16,[IntPtr]::Zero,[IntPtr]::Zero)){throw "Fermer Medusa / Close Medusa"}
   if(!$p.WaitForExit(3500)){throw "Arrêt impossible / Cannot stop $name"}
  }
 }
}
function Start-CaptureVersion([string]$path){
 $p=Start-Process -FilePath $path -WindowStyle Hidden -PassThru
 if($p.WaitForExit(1100)){throw "Démarrage impossible / Cannot start $path"}
}
$prior=Join-Path $root 'Medusa.previous.exe'
function Restore-Capture {
 if(Test-Path $prior){
  if(!(Test-Path $link) -or $sh.CreateShortcut($link).TargetPath -ne $exe){throw 'Conflit / Shortcut conflict'}
  Stop-CaptureVersion $exe
  Copy-Item -LiteralPath $prior -Destination $exe -Force
  Start-CaptureVersion $exe
  return
 }
 if((Test-Path $link) -and $sh.CreateShortcut($link).TargetPath -ne $exe){throw 'Conflit / Shortcut conflict'}
 if((Test-Path $backup) -and (Test-Path $old)){throw 'Conflit / Backup conflict'}
 Stop-CaptureVersion $exe
 if(Test-Path $link){Remove-Item -LiteralPath $link}
 if(Test-Path $backup){Move-Item -LiteralPath $backup -Destination $old;Start-CaptureVersion $prev}
}
if($env:MEDUSA_RESTORE -eq '1'){Restore-Capture;exit 0}
if((Get-Item -LiteralPath $env:MEDUSA_SOURCE).VersionInfo.ProductVersion -ne '1.3.0'){throw 'Version invalide / Invalid version'}
if((Test-Path $exe) -and (Get-FileHash $exe).Hash -ne (Get-FileHash $env:MEDUSA_SOURCE).Hash){
 if((Get-Item $exe).VersionInfo.ProductVersion -ne '1.2.1' -or !(Test-Path $link) -or $sh.CreateShortcut($link).TargetPath -ne $exe){throw 'Conflit / Existing version'}
 if((Test-Path $prior) -and (Get-Item $prior).VersionInfo.ProductVersion -notin @('1.2.0','1.2.1')){throw 'Conflit / Backup conflict'}
 Copy-Item -LiteralPath $exe -Destination $prior -Force
 Stop-CaptureVersion $exe
 try{
  Copy-Item -LiteralPath $env:MEDUSA_SOURCE -Destination $exe -Force
  if((Get-FileHash $exe).Hash -ne (Get-FileHash $env:MEDUSA_SOURCE).Hash){throw 'Copie incorrecte / Copy failure'}
  Start-CaptureVersion $exe
  $shortcut=$sh.CreateShortcut($link);$shortcut.IconLocation="$exe,0";$shortcut.Save()
 } catch {Restore-Capture;throw}
 exit 0
}
if(Test-Path $link){
 if($sh.CreateShortcut($link).TargetPath -ne $exe -or (Test-Path $old)){throw 'Conflit / Startup conflict'}
 if(!(Get-Process Medusa -ErrorAction SilentlyContinue|Where-Object Path -eq $exe)){Start-CaptureVersion $exe}
 exit 0
}
if((Test-Path $backup) -or (Test-Path (Join-Path $startup 'CaptureFenetre.ahk.lnk'))){throw 'Conflit / Startup conflict'}
if((Test-Path $old) -and ($sh.CreateShortcut($old).TargetPath -ne $prev -or !(Test-Path $prev))){throw 'Raccourci inattendu / Unexpected shortcut'}
New-Item $root -ItemType Directory -Force | Out-Null
Copy-Item -LiteralPath $env:MEDUSA_SOURCE -Destination $exe -Force
if((Get-FileHash $exe).Hash -ne (Get-FileHash $env:MEDUSA_SOURCE).Hash){throw 'Copie incorrecte / Copy failure'}
$prefs=Join-Path $env:LOCALAPPDATA 'Medusa'
$before=Join-Path $env:LOCALAPPDATA 'Méduza\settings.dat'
if((Test-Path $before) -and !(Test-Path (Join-Path $prefs 'settings.dat'))){
 New-Item $prefs -ItemType Directory -Force | Out-Null
 Copy-Item -LiteralPath $before -Destination $prefs
}
if(Test-Path $old){Move-Item -LiteralPath $old -Destination $backup}
try {
 Stop-CaptureVersion $prev
 Start-CaptureVersion $exe
 $s=$sh.CreateShortcut($link);$s.TargetPath=$exe;$s.WorkingDirectory=$root;$s.IconLocation="$exe,0";$s.Save()
 if($sh.CreateShortcut($link).TargetPath -ne $exe){throw 'Raccourci incorrect / Shortcut failure'}
} catch {Restore-Capture;throw}
