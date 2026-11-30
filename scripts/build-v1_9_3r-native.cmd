@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNNATIVE=%HZNROOT%\artifacts\v1_9_3r\native"
set "HZNSOURCE=%HZNNATIVE%\source"
if not exist "%HZNNATIVE%\obj" mkdir "%HZNNATIVE%\obj"
if not exist "%HZNNATIVE%\build\bin" mkdir "%HZNNATIVE%\build\bin"
set INCLUDE > "%HZNNATIVE%\compiler-includes.txt"
set LIB > "%HZNNATIVE%\compiler-libraries.txt"
where cl > "%HZNNATIVE%\compiler-path.txt"
dumpbin /exports "%HZNROOT%\runtimes\llama-b12015\ggml-base.dll" > "%HZNNATIVE%\base-exports.txt"
if errorlevel 1 exit /b 1
dumpbin /exports "%HZNROOT%\runtimes\llama-b12015\ggml-cpu-x64.dll" > "%HZNNATIVE%\cpu-exports.txt"
if errorlevel 1 exit /b 1
python -B "%~dp0prepare-v1_9_3r-imports.py"
if errorlevel 1 exit /b 1
lib /nologo /def:"%HZNNATIVE%\ggml-base.def" /machine:x64 /out:"%HZNNATIVE%\ggml-base.lib"
if errorlevel 1 exit /b 1
lib /nologo /def:"%HZNNATIVE%\ggml-cpu-x64.def" /machine:x64 /out:"%HZNNATIVE%\ggml-cpu-x64.lib"
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNSOURCE%\src" /I"%HZNSOURCE%\include" /I"%HZNSOURCE%\ggml\include" /I"%HZNSOURCE%\ggml\src" /c "%HZNNATIVE%\native-moe-methods.cpp" "%HZNNATIVE%\native-support-methods.cpp" "%HZNSOURCE%\src\llama-hparams.cpp" "%HZNNATIVE%\precision-policy.cpp" "%HZNROOT%\crates\horizon-cache-prototype\native-seam\seam.cpp" /Fo"%HZNNATIVE%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /dll /machine:x64 /opt:ref,noicf /debug:full /map:"%HZNNATIVE%\build\seam.map" /out:"%HZNNATIVE%\build\bin\horizon_native_seam.dll" "%HZNNATIVE%\obj\native-moe-methods.obj" "%HZNNATIVE%\obj\native-support-methods.obj" "%HZNNATIVE%\obj\llama-hparams.obj" "%HZNNATIVE%\obj\precision-policy.obj" "%HZNNATIVE%\obj\seam.obj" "%HZNNATIVE%\ggml-base.lib" "%HZNNATIVE%\ggml-cpu-x64.lib"
exit /b %errorlevel%
