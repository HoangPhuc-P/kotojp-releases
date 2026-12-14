@echo off
setlocal
echo ============================================================
echo   BIEN DICH UNG DUNG WINDOWS PC - NIHONGO WPF
echo ============================================================
echo.

cd /d "%~dp0"

set "CSC=C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
set "WPF_LIB=C:\Windows\Microsoft.NET\Framework64\v4.0.30319\WPF"
set "REF_LIB=C:\Program Files (x86)\Reference Assemblies\Microsoft\Framework\.NETFramework\v4.8"

echo [1/2] Dong bo du lieu vocab_data.json...
if exist "..\vocab_data.json" (
    copy /y "..\vocab_data.json" "vocab_data.json" >nul
    echo       - Da dong bo vocab_data.json tu thu muc goc
)

echo [2/2] Bien dich NihonGO.exe (C# WPF + Nhung tai nguyen truc tiep)...
"%CSC%" /target:winexe /codepage:65001 /lib:"%WPF_LIB%","%REF_LIB%" /r:PresentationFramework.dll /r:PresentationCore.dll /r:WindowsBase.dll /r:System.Xaml.dll /r:System.Web.Extensions.dll /resource:vocab_data.json,vocab_data.json /out:NihonGO.exe NihonGO.cs

if errorlevel 1 goto error

echo.
echo ============================================================
echo   THANH CONG! File NihonGO.exe da san sang khoi chay!
echo ============================================================
goto end

:error
echo.
echo [LOI] Khong the bien dich NihonGO.exe! Vui long kiem tra lai.

:end
pause
exit /b %errorlevel%
