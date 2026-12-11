# Teste do caminho do filtro UAExt: abrir \\.\Class#UsbAudioExtension&0C76&1612
# e enviar um bloco inofensivo (cmd 0x0002 = Virtual7ch1 OnOff, valor 0 = OFF,
# que e o estado atual conforme LastProfile.ini 7ch1EN=0).
$ErrorActionPreference = "Stop"
$code = @"
using System;
using System.Runtime.InteropServices;
public class K {
  [DllImport("kernel32", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern IntPtr CreateFile(string name, uint access, uint share, IntPtr sec, uint disp, uint flags, IntPtr tmpl);
  [DllImport("kernel32", SetLastError=true)]
  public static extern bool DeviceIoControl(IntPtr h, uint ioControl, byte[] inBuf, uint inSize, byte[] outBuf, uint outSize, out uint returned, IntPtr overlapped);
  [DllImport("kernel32")]
  public static extern bool CloseHandle(IntPtr h);
}
"@
Add-Type -TypeDefinition $code

$h = [K]::CreateFile('\\.\Class#UsbAudioExtension&0C76&1612', [uint32]3221225472, [uint32]3, [IntPtr]::Zero, [uint32]3, [uint32]0, [IntPtr]::Zero)
$invalid = [IntPtr]::new(-1)
if ($h -eq [IntPtr]::Zero -or $h -eq $invalid) {
  Write-Host ("FILTRO: NAO abriu, err=" + [Runtime.InteropServices.Marshal]::GetLastWin32Error())
  exit 1
}
Write-Host "FILTRO: abriu OK"

# bloco 286 bytes: WORD cmd=0x0002, DWORD value=0, resto zero
$block = New-Object byte[] 286
$block[0] = 0x02; $block[1] = 0x00
$block[2] = 0; $block[3] = 0; $block[4] = 0; $block[5] = 0
$ret = [uint32]0
$ok = [K]::DeviceIoControl($h, [uint32]0x8232800, $block, [uint32]286, $block, [uint32]286, [ref]$ret, [IntPtr]::Zero)
$err = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
Write-Host ("IOCTL cmd=0x0002 val=0: ok={0} ret={1} err={2}" -f $ok, $ret, $err)
if (-not $ok) { Write-Host ("bloco devolvido: " + (($block[0..15] | ForEach-Object { $_.ToString('X2') }) -join ' ')) }
[K]::CloseHandle($h) | Out-Null
Write-Host "fim"