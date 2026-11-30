@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNNATIVE=%HZNROOT%\artifacts\v1_9_3r\native"
set "HZNSOURCE=%HZNNATIVE%\source"
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /DNDEBUG /DGGML_SHARED /DGGML_BACKEND_SHARED /Zs /showIncludes /I"%HZNSOURCE%\src" /I"%HZNSOURCE%\include" /I"%HZNSOURCE%\ggml\include" /I"%HZNSOURCE%\ggml\src" "%HZNNATIVE%\native-moe-methods.cpp" "%HZNNATIVE%\native-support-methods.cpp" "%HZNSOURCE%\src\llama-hparams.cpp" "%HZNNATIVE%\precision-policy.cpp" "%HZNROOT%\crates\horizon-cache-prototype\native-seam\seam.cpp"
exit /b %errorlevel%
