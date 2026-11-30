@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNPIN=%HZNROOT%\artifacts\v1_9_3r\native"
set "HZNSOURCE=%HZNPIN%\source"
set "HZNOUT=%HZNROOT%\artifacts\v1_9_5d\native"
python -B "%~dp0prepare_v1_9_5d.py" --preflight
if errorlevel 1 exit /b 1
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNOUT%" /I"%HZNSOURCE%\src" /I"%HZNSOURCE%\include" /I"%HZNSOURCE%\ggml\include" /I"%HZNSOURCE%\ggml\src" /c "%HZNPIN%\native-moe-methods.cpp" "%HZNPIN%\native-support-methods.cpp" "%HZNSOURCE%\src\llama-hparams.cpp" "%HZNPIN%\precision-policy.cpp" "%HZNOUT%\real_layer.cpp" "%HZNOUT%\native-residual-support.cpp" /Fo"%HZNOUT%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /dll /machine:x64 /opt:ref,noicf /out:"%HZNOUT%\bin\horizon_real_layer.dll" "%HZNOUT%\obj\native-moe-methods.obj" "%HZNOUT%\obj\native-support-methods.obj" "%HZNOUT%\obj\llama-hparams.obj" "%HZNOUT%\obj\precision-policy.obj" "%HZNOUT%\obj\real_layer.obj" "%HZNOUT%\obj\native-residual-support.obj" "%HZNPIN%\ggml-base.lib" "%HZNPIN%\ggml-cpu-x64.lib"
if errorlevel 1 exit /b 1
set "HZNA=%HZNROOT%\artifacts\v1_9_5a\native"
set "HZNSRC=%HZNA%\source"
set "HZNOUT=%HZNROOT%\artifacts\v1_9_5d\prefix-native"
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNOUT%" /I"%HZNA%" /I"%HZNROOT%\crates\horizon-cache-prototype\native-attention" /I"%HZNROOT%\artifacts\v1_9_5b" /I"%HZNSRC%\src" /I"%HZNSRC%\include" /I"%HZNSRC%\ggml\include" /I"%HZNSRC%\ggml\src" /c "%HZNA%\native-attention.cpp" "%HZNA%\native-model-lifetime.cpp" "%HZNA%\native-empty-vocab.cpp" "%HZNA%\native-context-support.cpp" "%HZNA%\native-support.cpp" "%HZNSRC%\src\llama-kv-cache.cpp" "%HZNSRC%\src\llama-memory.cpp" "%HZNSRC%\src\llama-batch.cpp" "%HZNSRC%\src\llama-hparams.cpp" "%HZNSRC%\src\llama-io.cpp" "%HZNSRC%\src\llama-mmap.cpp" "%HZNROOT%\crates\horizon-cache-prototype\native-attention\two_token.cpp" /Fo"%HZNOUT%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /machine:x64 /debug /opt:ref,noicf /out:"%HZNOUT%\bin\horizon_two_token.exe" "%HZNOUT%\obj\native-attention.obj" "%HZNOUT%\obj\native-model-lifetime.obj" "%HZNOUT%\obj\native-empty-vocab.obj" "%HZNOUT%\obj\native-context-support.obj" "%HZNOUT%\obj\native-support.obj" "%HZNOUT%\obj\llama-kv-cache.obj" "%HZNOUT%\obj\llama-memory.obj" "%HZNOUT%\obj\llama-batch.obj" "%HZNOUT%\obj\llama-hparams.obj" "%HZNOUT%\obj\llama-io.obj" "%HZNOUT%\obj\llama-mmap.obj" "%HZNOUT%\obj\two_token.obj" "%HZNPIN%\ggml-base.lib" "%HZNPIN%\ggml-cpu-x64.lib" psapi.lib bcrypt.lib
if errorlevel 1 exit /b 1
python -B "%~dp0prepare_v1_9_5d.py" --record
exit /b %errorlevel%
