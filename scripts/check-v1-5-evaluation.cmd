@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo test --offline -j 2 -p horizon-core --test evaluation approved_nine_request_evaluation -- --ignored --nocapture
