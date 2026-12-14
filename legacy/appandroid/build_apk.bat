@echo off
setlocal
echo ============================================================
echo   TU DONG DONG GOI UNG DUNG ANDROID - NIHONGO APK
echo ============================================================
echo.

cd /d "%~dp0"

set "JAVA_HOME=C:\Program Files\Android\openjdk\jdk-21.0.8"
set "PATH=%JAVA_HOME%\bin;%PATH%"
set "SDK_BUILD_TOOLS=C:\Program Files (x86)\Android\android-sdk\build-tools\36.0.0"
set "ANDROID_JAR=C:\Program Files (x86)\Android\android-sdk\platforms\android-35\android.jar"

echo [1/6] Dong bo du lieu tu vung moi nhat...
if exist "..\vocab_data.json" (
    copy /y "..\vocab_data.json" "assets\vocab_data.json" >nul
    powershell -NoProfile -Command "$json = [System.IO.File]::ReadAllText('assets\vocab_data.json', [System.Text.Encoding]::UTF8); [System.IO.File]::WriteAllText('assets\vocab_data.js', 'window.VOCAB_DATA = ' + $json + ';', [System.Text.Encoding]::UTF8)"
    echo       - Da dong bo tu ..\vocab_data.json
) else if exist "..\apppc\vocab_data.json" (
    copy /y "..\apppc\vocab_data.json" "assets\vocab_data.json" >nul
    powershell -NoProfile -Command "$json = [System.IO.File]::ReadAllText('assets\vocab_data.json', [System.Text.Encoding]::UTF8); [System.IO.File]::WriteAllText('assets\vocab_data.js', 'window.VOCAB_DATA = ' + $json + ';', [System.Text.Encoding]::UTF8)"
    echo       - Da dong bo tu ..\apppc\vocab_data.json
)

echo [2/6] Bien dich tai nguyen Android (aapt2 compile)...
if exist "compiled_res.zip" del /f /q "compiled_res.zip"
"%SDK_BUILD_TOOLS%\aapt2.exe" compile --dir res -o compiled_res.zip
if errorlevel 1 goto error

echo [3/6] Lien ket goi ung dung (aapt2 link)...
if exist "unaligned.apk" del /f /q "unaligned.apk"
"%SDK_BUILD_TOOLS%\aapt2.exe" link -I "%ANDROID_JAR%" compiled_res.zip --manifest AndroidManifest.xml -o unaligned.apk --java src -A assets --auto-add-overlay
if errorlevel 1 goto error

echo [4/6] Bien dich ma nguon Java (javac)...
if not exist "bin" mkdir "bin"
"%JAVA_HOME%\bin\javac.exe" -cp "%ANDROID_JAR%" -d bin --release 8 src\com\nihongo\app\*.java
if errorlevel 1 goto error

echo [5/6] Chuyen doi ma may ao Android (d8)...
if not exist "bin\dex" mkdir "bin\dex"
call "%SDK_BUILD_TOOLS%\d8.bat" --output bin\dex bin\com\nihongo\app\*.class --lib "%ANDROID_JAR%" --min-api 26
if errorlevel 1 goto error
"%JAVA_HOME%\bin\jar.exe" -uf unaligned.apk -C bin\dex classes.dex
if errorlevel 1 goto error

echo [6/6] Toi uu va ky chung chi APK (zipalign + apksigner)...
if exist "aligned.apk" del /f /q "aligned.apk"
"%SDK_BUILD_TOOLS%\zipalign.exe" -v -p -f 4 unaligned.apk aligned.apk >nul
if errorlevel 1 goto error

if not exist "debug.keystore" (
    "%JAVA_HOME%\bin\keytool.exe" -genkey -v -keystore debug.keystore -storepass android -alias androiddebugkey -keypass android -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
)

if exist "NihonGO.apk" del /f /q "NihonGO.apk"
call "%SDK_BUILD_TOOLS%\apksigner.bat" sign --ks debug.keystore --ks-pass pass:android --ks-key-alias androiddebugkey --key-pass pass:android --out NihonGO.apk aligned.apk
if errorlevel 1 goto error

:: Don dep file tam
if exist "compiled_res.zip" del /f /q "compiled_res.zip"
if exist "unaligned.apk" del /f /q "unaligned.apk"
if exist "aligned.apk" del /f /q "aligned.apk"

echo.
echo ============================================================
echo   THANH CONG! File NihonGO.apk da san sang de cai len dien thoai!
echo ============================================================
goto end

:error
echo.
echo [LOI] Co loi trong qua trinh dong goi APK!

:end
pause
exit /b %errorlevel%
