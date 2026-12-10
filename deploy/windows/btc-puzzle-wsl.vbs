' Arranca WSL en segundo plano (sin ventana) al iniciar sesión en Windows y lo mantiene vivo,
' para que systemd lance el servicio "loteria".  install.sh lo copia a la carpeta Inicio:
'   %APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup
' Para desactivarlo basta con borrar ese archivo.
CreateObject("WScript.Shell").Run "wsl.exe -d __DISTRO__ --exec sleep infinity", 0, False
