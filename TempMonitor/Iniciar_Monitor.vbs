Set fso = CreateObject("Scripting.FileSystemObject")
currentDir = fso.GetParentFolderName(WScript.ScriptFullName)
Set UAC = CreateObject("Shell.Application")
UAC.ShellExecute "cmd.exe", "/c cd /d """ & currentDir & """ && start """" pythonw overlay.pyw", "", "runas", 0
