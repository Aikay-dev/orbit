using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

// A batch is an in-memory list of specific files. The embedded UI never supplies
// filenames or directories to this class. Never follow links or recurse.
sealed class QuickCleanup {
    const int Limit = 500;
    const uint ReadAttributes = 0x80, DeleteAccess = 0x10000, OpenReparsePoint = 0x200000;
    const uint Allowed = (uint)(FileAttributes.Archive | FileAttributes.Normal |
        FileAttributes.Temporary | FileAttributes.NotContentIndexed | FileAttributes.Compressed);
    [StructLayout(LayoutKind.Sequential)]
    struct Info {
        public uint attributes, createdLow, createdHigh, accessLow, accessHigh, writtenLow,
            writtenHigh, volume, sizeHigh, sizeLow, links, indexHigh, indexLow;
        public long Length { get { return Join(sizeHigh,sizeLow); } }
        public long Created { get { return Join(createdHigh,createdLow); } }
        public long Written { get { return Join(writtenHigh,writtenLow); } }
        static long Join(uint hi,uint lo) { return ((long)hi << 32) | lo; }
        public bool Same(Info other) {
            return volume==other.volume && indexHigh==other.indexHigh && indexLow==other.indexLow &&
                Created==other.Created && Written==other.Written && Length==other.Length && attributes==other.attributes;
        }
    }
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)]
    static extern SafeFileHandle CreateFile(string path,uint access,uint share,IntPtr security,uint mode,uint flags,IntPtr template);
    [DllImport("kernel32.dll")]
    static extern bool GetFileInformationByHandle(SafeFileHandle h,out Info info);
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)]
    static extern uint GetFinalPathNameByHandle(SafeFileHandle h,StringBuilder path,uint size,uint flags);
    [DllImport("kernel32.dll")]
    static extern bool SetFileInformationByHandle(SafeFileHandle h,int kind,ref byte disposition,uint size);

    readonly Dictionary<string,Info> items = new Dictionary<string,Info>(StringComparer.OrdinalIgnoreCase);
    public int Count { get { return items.Count; } }
    public long Bytes { get { return items.Values.Sum(i=>i.Length); } }
    public object[] Files {
        get { return items.OrderByDescending(i=>i.Value.Length).Select(i=>(object)new {
            name=Path.GetFileName(i.Key), bytes=i.Value.Length,
            modified=DateTime.FromFileTimeUtc(i.Value.Written).ToLocalTime().ToShortDateString()
        }).ToArray(); }
    }
    public bool Limited { get; private set; }

    public static QuickCleanup Preview() {
        string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        if(String.IsNullOrEmpty(local))throw new IOException("Local app data is unavailable.");
        return new QuickCleanup(Path.Combine(local,"Temp"));
    }
    QuickCleanup(string root) {
        string folder=Path.GetFullPath(root);
        if(folder.StartsWith(@"\\") || new DriveInfo(Path.GetPathRoot(folder)).DriveType!=DriveType.Fixed ||
            (File.GetAttributes(folder)&FileAttributes.ReparsePoint)!=0)
            throw new IOException("A regular local temporary folder is required.");
        foreach(string path in Directory.EnumerateFiles(folder,"*.tmp",SearchOption.TopDirectoryOnly)){
            if(!String.Equals(Path.GetExtension(path),".tmp",StringComparison.OrdinalIgnoreCase))continue;
            if(Count==Limit){Limited=true;break;}
            Inspect(path,false);
        }
    }
    bool Inspect(string path,bool remove) {
        // Obtain an exclusive handle and check the final path, identity and
        // timestamps on that same handle before setting its delete disposition.
        using(var h=CreateFile(path,ReadAttributes|DeleteAccess,0,IntPtr.Zero,3,OpenReparsePoint,IntPtr.Zero)){
            Info i;
            if(h.IsInvalid || !GetFileInformationByHandle(h,out i))return false;
            long cutoff=DateTime.UtcNow.AddDays(-14).ToFileTimeUtc();
            if((i.attributes & ~Allowed)!=0 || i.links!=1 || i.Length<=0 ||
                i.Created<=0 || i.Created>cutoff || i.Written<=0 || i.Written>cutoff)return false;
            var final=new StringBuilder(1024);
            uint n=GetFinalPathNameByHandle(h,final,(uint)final.Capacity,0);
            if(n==0 || n>=final.Capacity || !String.Equals(final.ToString(),@"\\?\"+path,StringComparison.Ordinal))return false;
            if(!remove){items[path]=i;return true;}
            Info original;
            if(!items.TryGetValue(path,out original) || !i.Same(original))return false;
            byte delete=1;
            return SetFileInformationByHandle(h,4,ref delete,1); // FileDispositionInfo
        }
    }
    public int Remove() {
        int removed=0;
        foreach(string path in items.Keys)if(Inspect(path,true))removed++;
        return removed;
    }

    // Only called with a fresh, isolated smoke-test profile.
    public static QuickCleanup Test(string home) {
        string dir=Directory.CreateDirectory(Path.Combine(home,"Fixture")).FullName;
        string nested=Directory.CreateDirectory(Path.Combine(dir,"Folder")).FullName;
        DateTime age=DateTime.UtcNow.AddDays(-21);
        foreach(string name in new[]{"eligible.tmp","changed.tmp","locked.tmp","replaced.tmp","new.tmp","recent.tmp","keep.txt","hidden.tmp","readonly.tmp",@"Folder\nested.tmp"}){
            string path=Path.Combine(dir,name);
            File.WriteAllText(path,"Temporary test data");
            if(name!="new.tmp")File.SetCreationTimeUtc(path,age);
            if(name!="recent.tmp")File.SetLastWriteTimeUtc(path,age);
        }
        File.SetAttributes(Path.Combine(dir,"hidden.tmp"),FileAttributes.Hidden);
        File.SetAttributes(Path.Combine(dir,"readonly.tmp"),FileAttributes.ReadOnly);
        var batch=new QuickCleanup(dir);
        if(batch.Count!=4)throw new IOException("Unexpected eligible file count: "+batch.Count);
        File.AppendAllText(Path.Combine(dir,"changed.tmp"),"Updated");
        // Same name, length and timestamps, but a new file ID.
        string replaced=Path.Combine(dir,"replaced.tmp");
        File.Move(replaced,Path.Combine(nested,"original.tmp"));
        File.WriteAllText(replaced,"Temporary test data");
        File.SetCreationTimeUtc(replaced,age);
        File.SetLastWriteTimeUtc(replaced,age);
        using(var guard=File.Open(Path.Combine(dir,"locked.tmp"),FileMode.Open,FileAccess.Read,FileShare.None)){
            if(batch.Remove()!=1 || File.Exists(Path.Combine(dir,"eligible.tmp")) ||
                Directory.GetFiles(dir).Length!=8 || !File.Exists(Path.Combine(nested,"nested.tmp")))
                throw new IOException("Cleanup boundaries failed.");
        }
        File.SetAttributes(Path.Combine(dir,"readonly.tmp"),FileAttributes.Normal);
        return new QuickCleanup(dir);
    }
}
