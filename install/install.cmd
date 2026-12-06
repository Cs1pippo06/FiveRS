@echo off
rem Installs FiveRS into the FXServer folder: double-click it after unpacking
rem the release next to FXServer.exe. Options, as for install.ps1:
rem   install.cmd -Server C:\path\to\server
rem   install.cmd -Uninstall
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0install.ps1" %*
set FIVERS_EXIT=%ERRORLEVEL%
echo.
pause
exit /b %FIVERS_EXIT%
