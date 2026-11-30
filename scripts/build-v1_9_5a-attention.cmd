@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNBASE=%HZNROOT%\artifacts\v1_9_5a\native"
set "HZNSRC=%HZNBASE%\source"
if not exist "%HZNBASE%\obj" mkdir "%HZNBASE%\obj"
if not exist "%HZNBASE%\bin" mkdir "%HZNBASE%\bin"
python -B "%~dp0record_v1_9_5a_native.py" --preflight
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNBASE%" /I"%HZNSRC%\src" /I"%HZNSRC%\include" /I"%HZNSRC%\ggml\include" /I"%HZNSRC%\ggml\src" /c "%HZNBASE%\native-attention.cpp" "%HZNBASE%\native-model-lifetime.cpp" "%HZNBASE%\native-empty-vocab.cpp" "%HZNBASE%\native-context-support.cpp" "%HZNBASE%\native-support.cpp" "%HZNSRC%\src\llama-kv-cache.cpp" "%HZNSRC%\src\llama-memory.cpp" "%HZNSRC%\src\llama-batch.cpp" "%HZNSRC%\src\llama-hparams.cpp" "%HZNSRC%\src\llama-io.cpp" "%HZNSRC%\src\llama-mmap.cpp" "%HZNROOT%\crates\horizon-cache-prototype\native-attention\attention.cpp" /Fo"%HZNBASE%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /machine:x64 /debug /map:"%HZNBASE%\native.map" /opt:ref,noicf /out:"%HZNBASE%\bin\horizon_native_attention.exe" "%HZNBASE%\obj\native-attention.obj" "%HZNBASE%\obj\native-model-lifetime.obj" "%HZNBASE%\obj\native-empty-vocab.obj" "%HZNBASE%\obj\native-context-support.obj" "%HZNBASE%\obj\native-support.obj" "%HZNBASE%\obj\llama-kv-cache.obj" "%HZNBASE%\obj\llama-memory.obj" "%HZNBASE%\obj\llama-batch.obj" "%HZNBASE%\obj\llama-hparams.obj" "%HZNBASE%\obj\llama-io.obj" "%HZNBASE%\obj\llama-mmap.obj" "%HZNBASE%\obj\attention.obj" "%HZNROOT%\artifacts\v1_9_3r\native\ggml-base.lib" "%HZNROOT%\artifacts\v1_9_3r\native\ggml-cpu-x64.lib" psapi.lib
if errorlevel 1 exit /b 1
python -B "%~dp0record_v1_9_5a_native.py"
exit /b %errorlevel%
