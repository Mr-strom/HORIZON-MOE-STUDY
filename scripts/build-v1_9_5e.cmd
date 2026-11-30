@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
set "HZNROOT=%~dp0.."
set "HZNPIN=%HZNROOT%\artifacts\v1_9_3r\native"
python -B "%~dp0prepare_v1_9_5e.py" --preflight
if errorlevel 1 exit /b 1
set "HZNA=%HZNROOT%\artifacts\v1_9_5a\native"
set "HZNSRC=%HZNA%\source"
set "HZNOUT=%HZNROOT%\artifacts\v1_9_5e\prefix-native"
cl /nologo /std:c++17 /EHsc /MD /O1 /Gy /Gw /Z7 /DNDEBUG /DNOMINMAX /DGGML_SHARED /DGGML_BACKEND_SHARED /I"%HZNOUT%" /I"%HZNA%" /I"%HZNROOT%\crates\horizon-cache-prototype\native-attention" /I"%HZNROOT%\artifacts\v1_9_5b" /I"%HZNSRC%\src" /I"%HZNSRC%\include" /I"%HZNSRC%\ggml\include" /I"%HZNSRC%\ggml\src" /c "%HZNA%\native-attention.cpp" "%HZNA%\native-model-lifetime.cpp" "%HZNA%\native-empty-vocab.cpp" "%HZNA%\native-context-support.cpp" "%HZNA%\native-support.cpp" "%HZNSRC%\src\llama-kv-cache.cpp" "%HZNSRC%\src\llama-memory.cpp" "%HZNSRC%\src\llama-batch.cpp" "%HZNSRC%\src\llama-hparams.cpp" "%HZNSRC%\src\llama-io.cpp" "%HZNSRC%\src\llama-mmap.cpp" "%HZNOUT%\two_token_prefix.cpp" /Fo"%HZNOUT%\obj\\"
if errorlevel 1 exit /b 1
link /nologo /machine:x64 /debug /opt:ref,noicf /out:"%HZNOUT%\bin\horizon_two_token_prefix.exe" "%HZNOUT%\obj\native-attention.obj" "%HZNOUT%\obj\native-model-lifetime.obj" "%HZNOUT%\obj\native-empty-vocab.obj" "%HZNOUT%\obj\native-context-support.obj" "%HZNOUT%\obj\native-support.obj" "%HZNOUT%\obj\llama-kv-cache.obj" "%HZNOUT%\obj\llama-memory.obj" "%HZNOUT%\obj\llama-batch.obj" "%HZNOUT%\obj\llama-hparams.obj" "%HZNOUT%\obj\llama-io.obj" "%HZNOUT%\obj\llama-mmap.obj" "%HZNOUT%\obj\two_token_prefix.obj" "%HZNPIN%\ggml-base.lib" "%HZNPIN%\ggml-cpu-x64.lib" psapi.lib bcrypt.lib
if errorlevel 1 exit /b 1
python -B "%~dp0prepare_v1_9_5e.py" --record
exit /b %errorlevel%
