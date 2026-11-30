@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNPIN=%HZNROOT%\artifacts\v1_9_3r\native"
set "HZNSOURCE=%HZNPIN%\source"
set "HZNOUT=%HZNROOT%\artifacts\v1_9_5c\native"
if not exist "%HZNOUT%\obj" mkdir "%HZNOUT%\obj"
if not exist "%HZNOUT%\bin" mkdir "%HZNOUT%\bin"
python -B "%~dp0record_v1_9_5c_worker.py" --preflight
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNOUT%" /I"%HZNSOURCE%\src" /I"%HZNSOURCE%\include" /I"%HZNSOURCE%\ggml\include" /I"%HZNSOURCE%\ggml\src" /c "%HZNPIN%\native-moe-methods.cpp" "%HZNPIN%\native-support-methods.cpp" "%HZNSOURCE%\src\llama-hparams.cpp" "%HZNPIN%\precision-policy.cpp" "%HZNOUT%\real_layer.cpp" "%HZNOUT%\native-residual-support.cpp" /Fo"%HZNOUT%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /dll /machine:x64 /opt:ref,noicf /out:"%HZNOUT%\bin\horizon_real_layer.dll" "%HZNOUT%\obj\native-moe-methods.obj" "%HZNOUT%\obj\native-support-methods.obj" "%HZNOUT%\obj\llama-hparams.obj" "%HZNOUT%\obj\precision-policy.obj" "%HZNOUT%\obj\real_layer.obj" "%HZNOUT%\obj\native-residual-support.obj" "%HZNPIN%\ggml-base.lib" "%HZNPIN%\ggml-cpu-x64.lib"
if errorlevel 1 exit /b 1
python -B "%~dp0record_v1_9_5c_worker.py"
exit /b %errorlevel%

