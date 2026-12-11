# Teste RGB via DLL OFICIAL (32-bit PowerShell). O usuario OBSERVA o headset.
# Escreve vermelho -> verde -> azul -> branco na paleta (modo 1, cor 1)
# com pausas de 4s. Se o espaco MCU deste firmware estiver vazio (como
# sugerem as leituras), nada mudara - esse e o objetivo do teste.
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
  public static extern void ZeroMemory(IntPtr dst, int len);

  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  public delegate int Fn1(IntPtr a);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
 public delegate int Fn2(int a, int b);
  [UnmanagedFunctionPointer(CallingConvention.StdCall)]
  public delegate int RgbColor(int zone, int mode, int color, int r, int g, int b, int timeout);
}
"@
Add-Type -TypeDefinition $code

$dll = "C:\Program Files (x86)\CAPTAIN Audio 7.1\DLL3S_UsbAudio16xx_x32.dll"
$env:PATH = (Split-Path $dll) + ";" + $env:PATH
$h = [Sss]::LoadLibrary($dll)
if ($h -eq [IntPtr]::Zero) { Write-Host "LoadLibrary FALHOU"; exit 1 }

# init SDK
$pSearch = [Sss]::GetProcAddress($h, "DLL3S_Search_Present_Device")
$buf = [Runtime.InteropServices.Marshal]::AllocHGlobal(1024)
[Sss]::ZeroMemory($buf, 1024)
$sd = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pSearch, [Sss+Fn1])
Write-Host ("Search rc={0}" -f $sd.Invoke($buf))
$pActive = [Sss]::GetProcAddress($h, "DLL3S_SetActive_Device")
$ad = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pActive, [Sss+Fn2])
Write-Host ("SetActive rc={0}" -f $ad.Invoke(0x0C76, 0x1612))

# SetRGB_Color(zone, mode, color, R, G, B, timeout)
$pRgb = [Sss]::GetProcAddress($h, "DLL3S_SetRGB_Color")
if ($pRgb -eq [IntPtr]::Zero) { Write-Host "SetRGB_Color nao encontrada"; exit 1 }
$rgb = [Runtime.InteropServices.Marshal]::GetDelegateForFunctionPointer($pRgb, [Sss+RgbColor])

Write-Host "OBSERVE O HEADSET AGORA - comecando em 10s..."
Start-Sleep -Seconds 10

$colors = @(
  @{ n = "VERMELHO"; r = 255; g = 0;   b = 0 },
  @{ n = "VERDE";     r = 0;   g = 255; b = 0 },
  @{ n = "AZUL";      r = 0;   g = 0;   b = 255 },
  @{ n = "BRANCO";    r = 255; g = 255; b = 255 }
)
foreach ($zone in @(0, 1)) {
  Write-Host ("--- zona {0} ---" -f $zone)
  foreach ($c in $colors) {
    $rc = $rgb.Invoke($zone, 1, 1, $c.r, $c.g, $c.b, 100)
    Write-Host ("SetRGB_Color(zone={0}, modo=1, cor=1, {1}) rc={2} - aguarde 4s" -f $zone, $c.n, $rc)
    Start-Sleep -Seconds 4
  }
}
Write-Host "fim. Se o LED mudou, desligar/ligar o headset restaura o padrao de firmware."