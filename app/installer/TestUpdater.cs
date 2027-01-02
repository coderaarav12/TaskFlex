using System;
using System.Diagnostics;
using System.IO;

class TestUpdater {
    static void Require(bool value,string description){
        if(!value)throw new Exception(description);
    }
    static void Invalid(string json, Version old){
        try{UpdateClient.ReadRelease(json,old);}
        catch(InvalidDataException){return;}
        throw new Exception("Bad release accepted");
    }
    static int Main(string[] args){
        try{
            var dir=AppDomain.CurrentDomain.BaseDirectory;
            var old=new Version(1,1,0);
            var v=new Version(1,1,1);
            const string metadata="{\"tag_name\":\"v1.1.1\",\"draft\":false,\"prerelease\":false,\"assets\":[{\"name\":\"TaskFlexSetup-1.1.1.exe\",\"size\":1024,\"state\":\"uploaded\"},{\"name\":\"TaskFlexSetup-1.1.1.exe.sig\",\"size\":384,\"state\":\"uploaded\"}]}";
            Require(UpdateClient.ReadRelease(metadata,old)==v,"Valid release");
            Require(UpdateClient.ReadRelease(metadata,v)==null,"Same release");
            Require(UpdateClient.ReadRelease(metadata,new Version(2,0,0))==null,"Downgrade");
            Invalid(metadata.Replace("draft\":false","draft\":true"),old);
            Invalid(metadata.Replace("prerelease\":false","prerelease\":true"),old);
            Invalid(metadata.Replace("v1.1.1","v1.1.1-beta"),old);
            Invalid(metadata.Replace("1024","200000000"),old);
            Invalid(metadata.Replace("exe.sig","exe.missing"),old);
            Invalid(metadata.Replace("uploaded","new"),old);
            foreach(var url in new[]{"http://github.com","https://github.com.invalid/","https://api.github.com:8080","https://user@github.com/","file:///C:/other"})
                Require(!UpdateClient.Allowed(new Uri(url)),"Unsafe redirect");
#if !SANDBOX_UPDATE
            Require(UpdateClient.Check(old)==v,"Expected GitHub stable release v1.1.1");
            UpdateClient.Fetch(v,old,dir);
#endif
            var path=Path.Combine(dir,"TaskFlexSetup-1.1.1.exe");
            var sig=File.ReadAllBytes(path+".sig");
            var data=File.ReadAllBytes(path);
            Func<Version,Version,bool> valid=(target,installed)=>UpdateClient.Trusted(new MemoryStream(data,false),sig,target,installed);
            Require(valid(v,old),"Valid signature");
            Require(!valid(new Version(1,1,2),old),"Wrong version");
            Require(!valid(v,v),"Same version");
            sig[1]^=1;
            Require(!valid(v,old),"Altered signature");
            sig[1]^=1;
            data[data.Length-1]^=1;
            Require(!valid(v,old),"Altered installer");
            Console.WriteLine("Release metadata, redirects, signature and tamper checks passed.");
#if SANDBOX_UPDATE
            Require(File.Exists(Path.Combine(Environment.GetEnvironmentVariable("TASKFLEX_TEST_DIR"),".taskflex-sandbox")),"Missing sandbox");
            UpdateClient.Apply(v,old,dir,Process.GetCurrentProcess().Id);
#endif
            return 0;
        }catch(Exception err){Console.Error.WriteLine(err);return 1;}
    }
}
