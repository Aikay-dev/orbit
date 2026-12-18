// Per-user package. Install and remove only the known payload. Never touch scans
// or preferences, which live separately under LocalAppData\Orbit\Data.
using System;
using System.IO;
using System.IO.Compression;
using System.Diagnostics;
using System.Linq;
using System.Windows.Forms;
using Microsoft.Win32;

class Setup {
    const string Key=@"Software\Microsoft\Windows\CurrentVersion\Uninstall\OrbitStorageExplorer";
    static readonly string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","OrbitStorageExplorer");
    static readonly string start=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs),"ORBIT Storage Explorer.lnk");
    static readonly string desktop=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),"ORBIT Storage Explorer.lnk");
    static readonly string[] files={"Orbit.exe","orbit-engine.exe","WebView2Loader.dll","Microsoft.Web.WebView2.Core.dll","Microsoft.Web.WebView2.Wpf.dll","LICENSE","THIRD-PARTY-NOTICES.txt"};
    static string FileAt(string name){return Path.Combine(root,name);}
    static void CheckDirectory(){
        if(Directory.Exists(root)&&(File.GetAttributes(root)&FileAttributes.ReparsePoint)!=0)
            throw new IOException("The installation directory is a link. Choose a regular directory.");
    }
    static string Extract(){
        var temp=Path.Combine(Path.GetTempPath(),"OrbitSetup-"+Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(temp);
        using(var data=typeof(Setup).Assembly.GetManifestResourceStream("orbit.zip"))
        using(var zip=new ZipArchive(data,ZipArchiveMode.Read)){
            if(zip.Entries.Count!=files.Length)throw new IOException("Unexpected package contents.");
            foreach(var name in files){
                var item=zip.GetEntry(name);
                if(item==null || item.Length==0)throw new IOException("Missing package file "+name);
                item.ExtractToFile(Path.Combine(temp,name));
            }
        }
        return temp;
    }
    static void Shortcut(string path,bool remove){
        if(remove&&!File.Exists(path))return;
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
        dynamic link=shell.CreateShortcut(path);
        if(File.Exists(path)&&!String.Equals(link.TargetPath,FileAt("Orbit.exe"),StringComparison.OrdinalIgnoreCase))return;
        if(remove){File.Delete(path);return;}
        link.TargetPath=FileAt("Orbit.exe");link.WorkingDirectory=root;
        link.Description="ORBIT Storage Explorer";link.IconLocation=FileAt("Orbit.exe")+",0";link.Save();
    }
    static bool Confirm(string message){
        return MessageBox.Show(message,"ORBIT Setup",MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes;
    }
    static void Install(string temp){
        CheckDirectory();
        bool existing=Registry.CurrentUser.OpenSubKey(Key)!=null;
        if(!existing&&Directory.Exists(root)&&Directory.EnumerateFileSystemEntries(root).Any())
            throw new IOException("The destination is already in use.");
        if(!Confirm("Install ORBIT 0.2.0 for your Windows account?\n\n"+root+"\n\nIncludes a Start menu shortcut. Close any running copy before continuing."))return;
        bool pin=Confirm("Add a desktop shortcut as well?");
        Directory.CreateDirectory(root);
        foreach(string name in files.Concat(new[]{"Uninstall.exe"})){
            string path=FileAt(name);
            if(File.Exists(path)&&(File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)throw new IOException("Unexpected link at "+path);
        }
        foreach(string name in files)File.Copy(Path.Combine(temp,name),FileAt(name),true);
        File.Copy(Application.ExecutablePath,FileAt("Uninstall.exe"),true);
        using(var reg=Registry.CurrentUser.CreateSubKey(Key)){
            reg.SetValue("DisplayName","ORBIT Storage Explorer");
            reg.SetValue("DisplayVersion","0.2.0");
            reg.SetValue("Publisher","Aikay-dev and ORBIT contributors");
            reg.SetValue("UninstallString","\""+FileAt("Uninstall.exe")+"\" /uninstall");
            reg.SetValue("InstallLocation",root);
            reg.SetValue("DisplayIcon",FileAt("Orbit.exe"));
            reg.SetValue("NoModify",1);reg.SetValue("NoRepair",1);
        }
        Shortcut(start,false);if(pin)Shortcut(desktop,false);
        if(Confirm("ORBIT has been installed. Launch it now?"))Process.Start(FileAt("Orbit.exe"));
    }
    static void Remove(){
        CheckDirectory();
        using(var reg=Registry.CurrentUser.OpenSubKey(Key)){
            if(reg==null || !root.Equals(reg.GetValue("InstallLocation")))return;
        }
        if(!Confirm("Uninstall ORBIT? Close the app first. Local preferences and scan history will be kept."))return;
        Shortcut(start,true);Shortcut(desktop,true);
        foreach(var name in files)File.Delete(FileAt(name));
        File.Delete(FileAt("Uninstall.exe"));
        if(!Directory.EnumerateFileSystemEntries(root).Any())Directory.Delete(root);
        Registry.CurrentUser.DeleteSubKey(Key,false);
        MessageBox.Show("ORBIT has been removed.","ORBIT Setup");
    }
    [STAThread]
    static int Main(string[] args){
        bool verify=args.Length==1&&args[0]=="--verify";
        try{
            if(args.Length==1&&args[0]=="/uninstall"){
                // Run the remover from the temp directory so Windows unlocks the original.
                var copy=Path.Combine(Path.GetTempPath(),"OrbitRemove-"+Guid.NewGuid().ToString("N")+".exe");
                File.Copy(Application.ExecutablePath,copy);
                Process.Start(copy,"/remove");return 0;
            }
            if(args.Length==1&&args[0]=="/remove"){Remove();return 0;}
            string temp=Extract();
            try{if(!verify)Install(temp);}
            finally{foreach(var name in files)File.Delete(Path.Combine(temp,name));Directory.Delete(temp);}
            return 0;
        }catch(Exception e){
            if(verify)Console.Error.WriteLine(e);
            else MessageBox.Show(e.Message,"ORBIT Setup",MessageBoxButtons.OK,MessageBoxIcon.Error);
            return 1;
        }
    }
}
