# Teste READ-ONLY da DLL oficial via PowerShell 32-bit (SysWOW64).
# Inicializa o SDK (Search + SetActive) e lê o registrador 0xE3 (firmware)
# pelo caminho oficial de handshake. Nenhum byte é escrito no dispositivo.
$ErrorActionPreference = "Stop"

$code = @"
using System;
using System.Runtime.InteropServices;
public static class Sss {
  [DllImport("kernel32", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern IntPtr LoadLibrary(string path);
  [DllImport("kernel32")]
  public static extern IntPtr GetProcAddress(IntPtr h, string name);
  [DllImport("kernel32")]
  public static extern IntPtr ZeroMemory(IntPtr dst, int len);

  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  public delegate int Fn1(IntPtr a);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  public delegate int Fn2(int a, int b);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  public delegate int Fn3(int zone, ref byte outv, int flag);
}
"@
Add-Type -TypeDefinition $code

$dll = "C:\Program Files (x86)\CAPTAIN Audio 7.1\DLL3S_UsbAudio16xx_x32.dll"
$env:PATH = (Split-Path $dll) + ";" + $env:PATH
$h = [Sss]::LoadLibrary($dll)
if ($h -eq [IntPtr]::Zero) {
  Write-Host ("LoadLibrary FALHOU, err={0}" -f [Runtime.InteropServices.Marshal]::GetLastWin32Error())
  exit 1
}
Write-Host ("DLL carregada: 0x{0:X8}" -f [int64]$h)

# 1) Search_Present_Device(buf[514]) — varre e preenche a tabela de dispositivos
$pSearch = [Sss]::GetProcAddress($h, "DLL3S_Search_Present_Device")
if ($pSearch -eq [IntPtr]::Zero) { Write-Host "export Search não encontrada"; exit 1 }
$buf = [Runtime.InteropServices.Marshal]::AllocHGlobal(1024)
[Sss]::ZeroMemory($buf, 1024) | Out-Null
$fdel = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pSearch, [Sss+Fn1])
$rc = $fdel.Invoke($buf)
$s = [Runtime.InteropServices.Marshal]::PtrToStringUni($buf)
Write-Host ("Search_Present_Device rc={0} buf='{1}'" -f $rc, $s)

# 2) SetActive_Device(vid, pid)
$pActive = [Sss]::GetProcAddress($h, "DLL3S_SetActive_Device")
$adel = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pActive, [Sss+Fn2])
$rc = $adel.Invoke(0x0C76, 0x1612)
Write-Host ("SetActive_Device(0C76,1612) rc={0}" -f $rc)

# 3) GetReportType(&tipo) — o que a tabela diz sobre este dispositivo
$pRT = [Sss]::GetProcAddress($h, "DLL3S_GetReportType")
if ($pRT -ne [IntPtr]::Zero) {
  $rtBuf = [Runtime.InteropServices.Marshal]::AllocHGlobal(4)
  $rtDel = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pRT, [Sss+Fn1])
  $rc = $rtDel.Invoke($rtBuf)
  $rt = [Runtime.InteropServices.Marshal]::ReadByte($rtBuf)
  Write-Host ("GetReportType rc={0} reportType={1} (0x{1:X2})" -f $rc, $rt)
} else { Write-Host "GetReportType não encontrada" }

# 4) GetFirmwareVersion(zone, &out, flag) — reg 0xE3 via handshake oficial
$pFw = [Sss]::GetProcAddress($h, "DLL3S_GetFirmwareVersion")
$fwdel = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pFw, [Sss+Fn3])
foreach ($zone in 0..3) {
  $out = [byte]0
  $rc = $fwdel.Invoke($zone, [ref]$out, 0)
  Write-Host ("GetFirmwareVersion zone={0}: rc={1} ver=0x{2:X2} ({2})" -f $zone, $rc, $out)
}
Write-Host "fim (somente leitura)"