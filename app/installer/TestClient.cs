using System;
using System.IO;
using System.Reflection;

// Run beside the sandbox build of the old client, with its normal application base.
class TestClient {
    [STAThread] static int Main() {
        try {
            if(!File.Exists(".taskflex-sandbox")||!File.Exists(@"..\test-public.xml"))return 2;
            var version=new Version(1,1,1);
            string file="TaskFlexSetup-"+version+".exe";
            string setup=Path.GetFullPath(Path.Combine("..",file));
            var app=Assembly.LoadFrom("TaskFlex.exe").GetType("TaskFlex",true);
            const BindingFlags flags=BindingFlags.NonPublic|BindingFlags.Static;
            var read=app.GetMethod("ReadRelease",flags);
            var trusted=app.GetMethod("TrustedSetup",flags);
            var start=app.GetMethod("StartSetup",flags);
            var meta="{\"tag_name\":\"v"+version+"\",\"assets\":[{\"name\":\""+file+"\"},{\"name\":\""+file+".sig\"}]}";
            if((Version)read.Invoke(null,new object[]{meta})!=version)throw new Exception("Update not recognized.");
            var sig=File.ReadAllBytes(setup+".sig");
            using(var stream=File.OpenRead(setup)){
                if(!(bool)trusted.Invoke(null,new object[]{stream,sig,version}))throw new Exception("Invalid test signature.");
                stream.Position=0;
                if((bool)trusted.Invoke(null,new object[]{stream,sig,new Version(1,1,2)}))throw new Exception("Unexpected version accepted.");
                stream.Position=0;
                sig[0]^=1;
                if((bool)trusted.Invoke(null,new object[]{stream,sig,version}))throw new Exception("Altered signature accepted.");
                sig[0]^=1;
            }
            start.Invoke(null,new object[]{setup,version,sig});
            return 0;
        }catch(Exception e){Console.Error.WriteLine(e);return 1;}
    }
}
