@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNBASE=%HZNROOT%\artifacts\v1_9_5c\prefix-native"
set "HZNA=%HZNROOT%\artifacts\v1_9_5a\native"
set "HZNSRC=%HZNA%\source"
if not exist "%HZNBASE%\obj" mkdir "%HZNBASE%\obj"
if not exist "%HZNBASE%\bin" mkdir "%HZNBASE%\bin"
python -B "%~dp0record_v1_9_5c_prefix.py" --preflight
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNA%" /I"%HZNROOT%\crates\horizon-cache-prototype\native-attention" /I"%HZNROOT%\artifacts\v1_9_5b" /I"%HZNSRC%\src" /I"%HZNSRC%\include" /I"%HZNSRC%\ggml\include" /I"%HZNSRC%\ggml\src" /c "%HZNA%\native-attention.cpp" "%HZNA%\native-model-lifetime.cpp" "%HZNA%\native-empty-vocab.cpp" "%HZNA%\native-context-support.cpp" "%HZNA%\native-support.cpp" "%HZNSRC%\src\llama-kv-cache.cpp" "%HZNSRC%\src\llama-memory.cpp" "%HZNSRC%\src\llama-batch.cpp" "%HZNSRC%\src\llama-hparams.cpp" "%HZNSRC%\src\llama-io.cpp" "%HZNSRC%\src\llama-mmap.cpp" "%HZNROOT%\artifacts\v1_9_5c\prefix_for_layer.cpp" /Fo"%HZNBASE%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /machine:x64 /debug /map:"%HZNBASE%\native.map" /opt:ref,noicf /out:"%HZNBASE%\bin\horizon_layer_prefix.exe" "%HZNBASE%\obj\native-attention.obj" "%HZNBASE%\obj\native-model-lifetime.obj" "%HZNBASE%\obj\native-empty-vocab.obj" "%HZNBASE%\obj\native-context-support.obj" "%HZNBASE%\obj\native-support.obj" "%HZNBASE%\obj\llama-kv-cache.obj" "%HZNBASE%\obj\llama-memory.obj" "%HZNBASE%\obj\llama-batch.obj" "%HZNBASE%\obj\llama-hparams.obj" "%HZNBASE%\obj\llama-io.obj" "%HZNBASE%\obj\llama-mmap.obj" "%HZNBASE%\obj\prefix_for_layer.obj" "%HZNROOT%\artifacts\v1_9_3r\native\ggml-base.lib" "%HZNROOT%\artifacts\v1_9_3r\native\ggml-cpu-x64.lib" psapi.lib bcrypt.lib
if errorlevel 1 exit /b 1
python -B "%~dp0record_v1_9_5c_prefix.py"
exit /b %errorlevel%


