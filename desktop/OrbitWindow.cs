// Windows host. The UI can request scans of enumerated drives or a folder
// chosen by the user. It never supplies an executable or a path to launch.
using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;
using System.Windows;
using System.Windows.Shell;
using System.Threading.Tasks;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using Forms = System.Windows.Forms;

class OrbitWindow : Window {
    readonly WebView2 web = new WebView2();
    readonly JavaScriptSerializer json = new JavaScriptSerializer { MaxJsonLength = 8388608 };
    readonly Dictionary<string,string> drives = new Dictionary<string,string>();
    readonly string home;
    readonly bool smoke;
    Process worker;
    string scope;
    bool running;
    bool closing;
    bool maintaining;
    QuickCleanup batch, fixture;
    string testRoot;
    int previewId;
    Forms.NotifyIcon tray;
    readonly UTF8Encoding utf8 = new UTF8Encoding(false);
    void TraceStage(string step) {
        if(smoke) File.AppendAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"smoke-test.log"),step+Environment.NewLine);
    }
    async void Capture(string name) {
        try {
            await System.Threading.Tasks.Task.Delay(300);
            using (var stream=File.Create(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"test-"+name+".png")))
                await web.CoreWebView2.CapturePreviewAsync(CoreWebView2CapturePreviewImageFormat.Png,stream);
            Notify("captured",name);
        } catch(Exception ex){ Fail(ex.Message); }
    }

    [STAThread]
    public static int Main(string[] args) {
        var app = new Application();
        return app.Run(new OrbitWindow(args.Length == 1 && args[0] == "--smoke"));
    }

    OrbitWindow(bool test) {
        smoke = test;
        home = smoke ? Path.Combine(Path.GetTempPath(), "OrbitSmoke-" + Guid.NewGuid().ToString("N"))
                     : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Orbit","Data");
        Title = "ORBIT  ·  Storage explorer";
        Width = Math.Min(1240, SystemParameters.WorkArea.Width * .93);
        Height = Math.Min(840, SystemParameters.WorkArea.Height * .92);
        MinWidth = 640; MinHeight = 480;
        WindowStartupLocation = WindowStartupLocation.CenterScreen;
        WindowChrome.SetWindowChrome(this,new WindowChrome {
            CaptionHeight=0, ResizeBorderThickness=new Thickness(5),
            GlassFrameThickness=new Thickness(0), CornerRadius=new CornerRadius(0),
            UseAeroCaptionButtons=false
        });
        Background=System.Windows.Media.Brushes.AliceBlue;
        web.Margin=new Thickness(5);
        StateChanged+=delegate {
            if(WindowState==WindowState.Minimized){
                if(smoke)Dispatcher.BeginInvoke(new Action(()=>SystemCommands.RestoreWindow(this)));
                return;
            }
            bool full=WindowState==WindowState.Maximized;
            web.Margin=full?new Thickness(0):new Thickness(5);
            if(web.CoreWebView2!=null)Notify("window",full?"max":"normal");
        };
        Content = web;
        if (smoke) { ShowInTaskbar = false; Opacity = 0; }
        Loaded += async delegate {
            try {
                TraceStage("Opening WebView2");
                Directory.CreateDirectory(home);
                if (smoke) {
                    testRoot=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,Guid.NewGuid().ToString("N"));
                    fixture=QuickCleanup.Test(testRoot);
                    TraceStage("Temporary file safeguards passed");
                    var timer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(45) };
                    timer.Tick += delegate { Fail("UI smoke test timed out"); }; timer.Start();
                }
                var env = await CoreWebView2Environment.CreateAsync(null,Path.Combine(home,"WebView"));
                TraceStage("Environment created");
                await web.EnsureCoreWebView2Async(env);
                TraceStage("Control ready");
                var core = web.CoreWebView2;
                core.Settings.AreDevToolsEnabled = false;
                core.Settings.AreDefaultContextMenusEnabled = false;
                core.Settings.AreHostObjectsAllowed = false;
                core.Settings.IsStatusBarEnabled = false;
                core.Settings.IsZoomControlEnabled = true;
                core.Settings.IsWebMessageEnabled = true;
                core.Settings.IsNonClientRegionSupportEnabled = true;
                // Only the embedded document can initiate the first navigation.
                // WebView2 can expose a data URI here for NavigateToString.
                bool first = true;
                core.NavigationStarting += (s,e) => {
                    if(!first || e.IsUserInitiated || !(e.Uri=="about:blank" || e.Uri.StartsWith("data:",StringComparison.OrdinalIgnoreCase))) e.Cancel=true;
                    first=false;
                };
                core.NewWindowRequested += (s,e) => e.Handled = true;
                core.PermissionRequested += (s,e) => e.State = CoreWebView2PermissionState.Deny;
                core.WebMessageReceived += (s,e) => {
                    try {
                        TraceStage("Page message from "+e.Source);
                        if (e.Source=="about:blank") Command(e.TryGetWebMessageAsString());
                    } catch(Exception ex) { Notify("error", ex.Message); }
                };
                core.NavigationCompleted += (s,e)=>{
                    TraceStage("Navigation "+e.IsSuccess+" "+e.WebErrorStatus);
                    if(smoke && !e.IsSuccess)Fail("Embedded page could not be loaded");
                };
                if(!smoke) CreateTray();
                using(var reader=new StreamReader(typeof(OrbitWindow).Assembly.GetManifestResourceStream("ui"),Encoding.UTF8))
                    core.NavigateToString(reader.ReadToEnd());
            } catch(Exception ex){ Fail("Unable to start ORBIT. Check the Microsoft Edge WebView2 Runtime.\n\n"+ex.Message); }
        };
        Closing += (s,e) => {
            if(maintaining && !smoke){e.Cancel=true;Notify("notice","Wait for cleanup to finish before closing.");return;}
            if(running && !smoke && MessageBox.Show(this,"Stop the active scan and close ORBIT?","ORBIT",MessageBoxButton.YesNo,MessageBoxImage.Question)!=MessageBoxResult.Yes) { e.Cancel=true;return; }
            closing = true;
            ShutdownWorker();
            if(tray!=null) tray.Dispose();
            web.Dispose();
        };
    }

    void CreateTray() {
        tray = new Forms.NotifyIcon { Icon=System.Drawing.Icon.ExtractAssociatedIcon(Forms.Application.ExecutablePath),Text="ORBIT" };
        var menu = new Forms.ContextMenuStrip();
        menu.Items.Add("Open ORBIT",null,(s,e)=>Restore());
        menu.Items.Add("Exit",null,(s,e)=>{ Restore();Close(); });
        tray.ContextMenuStrip = menu;
        tray.DoubleClick += (s,e)=>Restore();
    }
    void Restore() {
        Show(); WindowState=WindowState.Normal; Activate(); tray.Visible=false;
    }
    void Fail(string message) {
        TraceStage(message);
        if(smoke){Console.Error.WriteLine(message);Application.Current.Shutdown(1);}
        else { MessageBox.Show(this,message,"ORBIT",MessageBoxButton.OK,MessageBoxImage.Error); Close(); }
    }
    void Post(string data) { if(!closing)web.CoreWebView2.PostWebMessageAsJson(data); }
    void Notify(string kind,string message) {
        if(smoke && kind=="error"){Fail(message);return;}
        Post(json.Serialize(new { @event=kind,message=message }));
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)]
    static extern bool GetVolumeInformation(string path,IntPtr name,uint n,out uint serial,IntPtr max,IntPtr flags,IntPtr format,uint len);
    void ListDrives() {
        var list = new List<object>();
        drives.Clear();
        foreach(var d in DriveInfo.GetDrives()){
            try{
                if((d.DriveType!=DriveType.Fixed && d.DriveType!=DriveType.Removable)||!d.IsReady||d.DriveFormat!="NTFS") continue;
                uint serial;
                bool known=GetVolumeInformation(d.Name,IntPtr.Zero,0,out serial,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,0);
                string key=d.Name.Substring(0,1);
                list.Add(new{key=key,root=d.Name,serial=known?serial.ToString():null,label=String.IsNullOrEmpty(d.VolumeLabel)?"Local Disk":d.VolumeLabel,free=d.AvailableFreeSpace,capacity=d.TotalSize});
                drives[key]=d.Name;
            }catch(IOException){}catch(UnauthorizedAccessException){}
        }
        Post(json.Serialize(new { @event="drives", items=list }));
    }

    string ReadState(){
        string file=Path.Combine(home,"settings.json");
        if(!File.Exists(file) || new FileInfo(file).Length>4194304) return "";
        return File.ReadAllText(file);
    }
    void WriteState(string value) {
        if(utf8.GetByteCount(value)>4194304){Notify("notice","History is full. Reduce the number of saved scans.");return;}
        string file=Path.Combine(home,"settings.json"),tmp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            File.WriteAllText(tmp,value,utf8);
            if(File.Exists(file)) File.Replace(tmp,file,null);
            else File.Move(tmp,file);
        }catch(IOException){Notify("notice","Could not save preferences or history. Check free space.");}
        finally{if(File.Exists(tmp))File.Delete(tmp);}
    }

    async void Cleanup(string operation,string id) {
        if(maintaining)return;
        maintaining=true;
        try {
            string status="";
            if(operation=="remove"){
                if(smoke || batch==null || batch.Count==0 || id!=previewId.ToString()){
                    Notify("maintenance","Preview expired. Check again.");return;
                }
                var approved=batch;
                await Task.Yield(); // Let WebView2 finish dispatching before opening a modal dialog.
                string warning="Permanently delete "+approved.Count+" previewed .tmp file(s) from your local Temp folder?\n\n"+
                    "Older temporary files may still be useful. This bypasses the Recycle Bin and cannot be undone.";
                if(MessageBox.Show(this,warning,"ORBIT cleanup",MessageBoxButton.YesNo,MessageBoxImage.Warning,MessageBoxResult.No)!=MessageBoxResult.Yes){
                    Notify("maintenance","Cancelled. No files removed.");return;
                }
                batch=null;
                int removed=await Task.Run(()=>approved.Remove());
                status=removed+" removed, "+(approved.Count-removed)+" skipped. Rescan to update scan results.";
                ListDrives();
            } else if(operation!="preview"){
                if(smoke)return;
                if(operation=="updates"){
                    var start=new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,"schtasks.exe"),
                        @"/Run /TN ""\Microsoft\Windows\Servicing\StartComponentCleanup"""){
                        WorkingDirectory=Environment.SystemDirectory, UseShellExecute=true, Verb="runas",
                        WindowStyle=ProcessWindowStyle.Hidden
                    };
                    int code=await Task.Run(delegate {
                        using(var task=Process.Start(start)){task.WaitForExit();return task.ExitCode;}
                    });
                    Notify("maintenance",code==0?"Windows accepted the request. Cleanup runs in the background.":"Windows could not start component cleanup. Try Disk Cleanup.");
                    return;
                }
                if(operation=="disk")Process.Start(new ProcessStartInfo(Path.Combine(Environment.SystemDirectory,"cleanmgr.exe")){
                    WorkingDirectory=Environment.SystemDirectory, UseShellExecute=true
                });
                else if(operation=="storage")Process.Start("ms-settings:storagerecommendations");
                else return;
                Notify("maintenance","Review the options in Windows before removing anything.");
                return;
            }
            batch=null;
            batch=smoke?fixture:await Task.Run(()=>QuickCleanup.Preview());
            Post(json.Serialize(new { @event="preview", id=++previewId, files=batch.Files, bytes=batch.Bytes, limited=batch.Limited, message=status }));
        } catch(Exception ex) {
            var win=ex as System.ComponentModel.Win32Exception;
            Notify("maintenance",win!=null && win.NativeErrorCode==1223?"Windows request cancelled.":"Cleanup unavailable. "+ex.Message);
        } finally {maintaining=false;}
    }

    void Command(string msg){
        if(msg==null || msg.Length>4194304)return;
        TraceStage(msg.Split('\t')[0]);
        if(msg.StartsWith("save\t")){WriteState(msg.Substring(5));return;}
        if(msg.StartsWith("copy\t")){Clipboard.SetText(msg.Substring(5));Notify("notice","Path copied");return;}
        if(msg.Contains("\n")||msg.Contains("\r"))return;
        var a=msg.Split('\t');
        switch(a[0]){
            case "ready":
                Post(json.Serialize(new { @event="init",state=ReadState(),smoke=smoke,maximized=WindowState==WindowState.Maximized }));
                ListDrives(); break;
            case "theme":
                Background=new System.Windows.Media.SolidColorBrush(a.Length==2 && a[1]=="dark"
                    ?System.Windows.Media.Color.FromRgb(25,29,53):System.Windows.Media.Color.FromRgb(227,232,251));
                break;
            case "window":
                if(a.Length!=2)break;
                if(a[1]=="minimize")SystemCommands.MinimizeWindow(this);
                if(a[1]=="maximize"){
                    if(WindowState==WindowState.Maximized)SystemCommands.RestoreWindow(this);
                    else SystemCommands.MaximizeWindow(this);
                }
                if(a[1]=="close")Close();
                break;
            case "cleanup":
                if(a.Length>=2)Cleanup(a[1],a.Length==3?a[2]:"");
                break;
            case "refresh": ListDrives();break;
            case "capture":
                if(smoke && a.Length==2 && new[]{"first","overview","explorer","dark","cleanup","compact"}.Contains(a[1])){
                    if(a[1]=="compact"){Width=655;Height=550;}
                    Capture(a[1]);
                }
                break;
            case "tray": if(tray!=null){tray.Visible=true;Hide();}break;
            case "scan":
                if(running||a.Length!=3)break;
                string path;
                if(a[1]=="folder"){
                    using(var picker=new Forms.FolderBrowserDialog{Description="Choose a local NTFS folder",ShowNewFolderButton=false}){
                        if(picker.ShowDialog()!=Forms.DialogResult.OK)return;
                        path=picker.SelectedPath;
                    }
                } else if(a[1]=="again"&&scope!=null)path=scope;
                else if(smoke&&a[1]=="test")path=Path.Combine(testRoot,"Fixture");
                else if(!drives.TryGetValue(a[1],out path))return;
                StartWorker(path,a[2]=="walk");break;
            case "stop": if(running&&worker!=null)Send("stop");break;
            case "query":
                if(worker!=null&&!running&&a.Length>=4&&msg.Length<2048&&
                new[]{"children","files","category","types","ext","search","review","reveal"}.Contains(a[1]))
                    Send(msg.Substring(6));
                break;
            case "pass":if(smoke)Application.Current.Shutdown(0);break;
            case "fail":if(smoke)Fail(msg);break;
        }
    }

    void Send(string value) {
        var bytes=utf8.GetBytes(value+"\n");
        var stream=worker.StandardInput.BaseStream;
        stream.Write(bytes,0,bytes.Length);
        stream.Flush();
    }
    void ShutdownWorker(){
        var old=worker;worker=null;running=false;
        if(old==null)return;
        try{
            if(!old.HasExited){old.StandardInput.Close();if(!old.WaitForExit(350))old.Kill();}
        }catch(InvalidOperationException){}catch(IOException){}
        old.Dispose();
    }
    void StartWorker(string path,bool walk) {
        ShutdownWorker(); scope=path;
        // Windows command-line quoting requires doubling trailing backslashes.
        string arg=path.TrimEnd('\\');
        arg+="".PadRight(2*(path.Length-arg.Length),'\\');
        var start=new ProcessStartInfo(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"orbit-engine.exe"),
            "--desktop \""+arg+"\" "+(walk?"walk":"batch")){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,
            RedirectStandardOutput=true,StandardOutputEncoding=utf8
        };
        var p=new Process{StartInfo=start};
        p.OutputDataReceived+=(s,e)=>{
            var raw=e.Data;
            if(closing)return;
            Dispatcher.BeginInvoke(new Action(()=>{
                if(closing||worker!=p)return;
                try{
                    if(raw==null){worker=null;running=false;p.Dispose();Notify("error","The scan engine exited unexpectedly. Please rescan.");return;}
                    if(raw.StartsWith("{\"event\":\"reveal\"")){
                        var row=json.Deserialize<Dictionary<string,object>>(raw);
                        Reveal((string)row["path"]);return;
                    }
                    if(raw.StartsWith("{\"event\":\"error\"")){worker=null;running=false;p.Dispose();}
                    if(raw.StartsWith("{\"event\":\"done\"")){running=false;ListDrives();}
                    Post(raw);
                }catch(Exception ex){Notify("error",ex.Message);}
            }));
        };
        p.Start();worker=p;running=true;
        // StreamWriter's default encoding follows the Windows console code page.
        // Query strings stay UTF-8 by writing directly to the redirected pipe.
        Post(json.Serialize(new { @event="start",scope=scope,engine=walk?"Walk":"Batch" }));
        p.BeginOutputReadLine();
    }
    [DllImport("shell32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    static extern IntPtr ILCreateFromPathW(string path);
    [DllImport("shell32.dll")]
    static extern int SHOpenFolderAndSelectItems(IntPtr item,uint count,IntPtr children,uint flags);
    [DllImport("shell32.dll")]
    static extern void ILFree(IntPtr id);
    void Reveal(string path){
        if(smoke)return;
        IntPtr item=ILCreateFromPathW(path);
        try{
            if(item==IntPtr.Zero||SHOpenFolderAndSelectItems(item,0,IntPtr.Zero,0)<0)Notify("notice","Windows could not locate that item.");
        }finally{if(item!=IntPtr.Zero)ILFree(item);}
    }
}
