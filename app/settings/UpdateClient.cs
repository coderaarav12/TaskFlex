using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

// Short-lived worker. No download URL, executable path or key comes from the release metadata.
internal static class UpdateClient {
    const string Repository="coderaarav12/TaskFlex";
    const string Latest="https://api.github.com/repos/"+Repository+"/releases/latest";
    const int MaxSetup=128*1024*1024;
    static readonly Version Current=new Version(Assembly.GetExecutingAssembly().GetName().Version.ToString(3));
    static readonly string Folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"TaskFlex Next","updates");
    class Asset { public string name {get;set;} public string state {get;set;} public long size {get;set;} }
    class Release {
        public string tag_name {get;set;}
        public bool draft {get;set;}
        public bool prerelease {get;set;}
        public Asset[] assets {get;set;}
    }
    static string Name(Version v){return "TaskFlexSetup-"+v+".exe";}
    static Version Parse(string s){
        Version v;
        if(!Regex.IsMatch(s??"", @"\A[0-9]{1,5}\.[0-9]{1,5}\.[0-9]{1,5}\z") ||
           !Version.TryParse(s,out v)||s!=v.ToString())throw new InvalidDataException();
        return v;
    }
    internal static Version ReadRelease(string text, Version installed){
        var r=new JavaScriptSerializer().Deserialize<Release>(text);
        if(r==null||r.draft||r.prerelease||!((r.tag_name??"").StartsWith("v",StringComparison.Ordinal)))
            throw new InvalidDataException();
        var v=Parse(r.tag_name.Substring(1));
        if(v<=installed)return null;
        var name=Name(v);
        if(r.assets==null)throw new InvalidDataException();
        var exe=r.assets.SingleOrDefault(a=>a.name==name);
        var sig=r.assets.SingleOrDefault(a=>a.name==name+".sig");
        if(exe==null||sig==null||exe.state!="uploaded"||sig.state!="uploaded"||
           exe.size<=0||exe.size>MaxSetup||sig.size!=384)throw new InvalidDataException();
        return v;
    }
    internal static bool Allowed(Uri uri){
        return uri.IsAbsoluteUri && uri.Scheme=="https" && uri.IsDefaultPort && uri.UserInfo=="" &&
            (uri.Host=="api.github.com"||uri.Host=="github.com"||
             uri.Host=="release-assets.githubusercontent.com"||uri.Host=="objects.githubusercontent.com");
    }
    static byte[] Get(string url,int limit){
        ServicePointManager.SecurityProtocol|=SecurityProtocolType.Tls12;
        using(var handler=new HttpClientHandler{AllowAutoRedirect=false,UseCookies=false})
        using(var client=new HttpClient(handler){Timeout=TimeSpan.FromSeconds(limit==MaxSetup?180:25),MaxResponseContentBufferSize=Math.Max(limit,1024*1024)}){
            client.DefaultRequestHeaders.UserAgent.ParseAdd("TaskFlex/"+Current);
            var location=new Uri(url);
            for(int i=0;i<5;i++){
                if(!Allowed(location))throw new InvalidDataException();
                using(var response=client.GetAsync(location).GetAwaiter().GetResult()){
                    if((int)response.StatusCode>=300&&(int)response.StatusCode<400&&response.Headers.Location!=null){
                        location=new Uri(location,response.Headers.Location);
                        continue;
                    }
                    response.EnsureSuccessStatusCode();
                    var bytes=response.Content.ReadAsByteArrayAsync().GetAwaiter().GetResult();
                    if(bytes.Length==0||bytes.Length>limit)throw new InvalidDataException();
                    return bytes;
                }
            }
        }
        throw new InvalidDataException();
    }
    internal static Version Check(Version installed){
        return ReadRelease(Encoding.UTF8.GetString(Get(Latest,1024*1024)),installed);
    }
    internal static bool Trusted(Stream setup,byte[] signature,Version version,Version installed){
        if(version<=installed||signature.Length!=384||setup.Length<=0||setup.Length>MaxSetup)return false;
        using(var key=new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("TaskFlex.UpdateKey")))
        using(var rsa=new RSACryptoServiceProvider())
        using(var sha=SHA256.Create()){
            rsa.PersistKeyInCsp=false;
            rsa.FromXmlString(key.ReadToEnd());
            var data=Encoding.ASCII.GetBytes("TaskFlex-v"+version+"\n").Concat(sha.ComputeHash(setup)).ToArray();
            return rsa.VerifyData(data,"SHA256",signature);
        }
    }
    static void Write(string file,byte[] data){
        var temp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
        try{
            using(var stream=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None))stream.Write(data,0,data.Length);
            if(File.Exists(file))File.Replace(temp,file,null);
            else File.Move(temp,file);
        }finally{if(File.Exists(temp))File.Delete(temp);}
    }
    internal static void Fetch(Version version, Version installed, string folder){
        if(version<=installed)throw new InvalidDataException();
        var url="https://github.com/"+Repository+"/releases/download/v"+version+"/"+Name(version);
        var signature=Get(url+".sig",384);
        var bytes=Get(url,MaxSetup);
        using(var stream=new MemoryStream(bytes,false))
            if(!Trusted(stream,signature,version,installed))throw new CryptographicException();
        Directory.CreateDirectory(folder);
        var path=Path.Combine(folder,Name(version));
        Write(path,bytes);
        Write(path+".sig",signature);
    }
    internal static void Apply(Version version,Version installed,string folder,int pid){
        var path=Path.Combine(folder,Name(version));
        if(pid<1||new FileInfo(path+".sig").Length!=384)throw new InvalidDataException();
        using(var stream=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read)){
            if(!Trusted(stream,File.ReadAllBytes(path+".sig"),version,installed))throw new CryptographicException();
            // The verified installer waits for the shell PID before replacing anything.
            using(var child=Process.Start(new ProcessStartInfo(path,"--update "+pid){
                UseShellExecute=false,WorkingDirectory=folder
            })){
                if(child==null)throw new IOException();
            }
        }
    }
    internal static int Run(string[] args){
        try{
            if(args.Length==1&&args[0]=="--update-check"){
                var version=Check(Current);
                using(var output=new StreamWriter(Console.OpenStandardOutput(),new UTF8Encoding(false)))
                    output.WriteLine(version==null?"current":version.ToString());
            }else if(args.Length==2&&args[0]=="--update-fetch"){
                Fetch(Parse(args[1]),Current,Folder);
            }else if(args.Length==3&&args[0]=="--update-apply"){
                Apply(Parse(args[1]),Current,Folder,Int32.Parse(args[2]));
            }else return 2;
            return 0;
        }catch(CryptographicException){return 3;}
        catch(InvalidDataException){return 4;}
        catch(Exception){return 1;}
    }
}
