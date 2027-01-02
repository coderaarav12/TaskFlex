using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;

[assembly: AssemblyTitle("TaskFlex Setup")]
[assembly: AssemblyProduct("TaskFlex")]
[assembly: AssemblyCompany("TaskFlex contributors")]
[assembly: AssemblyCopyright("Copyright © 2026 TaskFlex contributors")]

class Setup {
    static readonly Assembly self=Assembly.GetExecutingAssembly();
    static readonly string version=self.GetName().Version.ToString(3);
#if UPDATE_TEST
    static readonly string destination=Environment.GetEnvironmentVariable("TASKFLEX_TEST_DIR");
    const string mutexName="TaskFlexUpdateTest";
#else
    static readonly string destination=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"Programs\TaskFlex");
    const string mutexName="OrbitDockAaravFalse";
#endif
    static readonly string app=Path.Combine(destination,"TaskFlex.exe");
    Window window;
    bool busy,finished;
    int slide;
    static readonly string[][] features={
        new[]{"Start","A new Start menu","Open pinned apps, widgets and recent files just above your taskbar."},
        new[]{"Tokens","AI token usage","Compare daily activity and check the limits for each connected account."},
        new[]{"Focus","Time to focus","Start a focus session or take a short break from the Pomodoro widget."}
    };
    static BitmapSource Picture(string name){
        using(var stream=Resource(name)){
            var decoder=new PngBitmapDecoder(stream,BitmapCreateOptions.PreservePixelFormat,BitmapCacheOption.OnLoad);
            var image=decoder.Frames[0];image.Freeze();return image;
        }
    }
    void ChangeSlide(int step){
        slide=(slide+step+features.Length)%features.Length;
        var feature=features[slide];
        var shot=UI<Image>("FeatureShot");
        shot.Source=Picture(feature[0]);
        System.Windows.Automation.AutomationProperties.SetName(shot,feature[1]+" with sample data");
        Text("FeatureTitle",feature[1]);Text("FeatureText",feature[2]);
        Text("FeatureIndex",(slide+1)+" / "+features.Length);
    }
    static Stream Resource(string name){return self.GetManifestResourceStream("Setup."+name);}
    T UI<T>(string name) where T:FrameworkElement{return (T)window.FindName(name);}
    void Text(string name,string text){UI<TextBlock>(name).Text=text;}
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr hwnd,int flag,ref int value,int size);
    static bool Running(){
        // 1.0.x uses a fixed mutex. The native shell has one per profile.
        foreach(var process in Process.GetProcessesByName("TaskFlex")){
            using(process){
                try{
                    if(String.Equals(process.MainModule.FileName,app,StringComparison.OrdinalIgnoreCase))return true;
                }catch(InvalidOperationException){}catch(System.ComponentModel.Win32Exception){}
            }
        }
        Mutex instance;
        if(!Mutex.TryOpenExisting(mutexName,out instance))return false;
        instance.Dispose();return true;
    }
    static bool UpdateBusy(){
        if(Running())return true;
        foreach(string name in new[]{"TaskFlex.Settings","python","pythonw"}){
            string expected=name=="TaskFlex.Settings"?Path.Combine(destination,name+".exe"):Path.Combine(destination,@"widgets\runtime",name+".exe");
            foreach(var process in Process.GetProcessesByName(name)){
                using(process){
                    try{if(String.Equals(process.MainModule.FileName,expected,StringComparison.OrdinalIgnoreCase))return true;}
                    catch(InvalidOperationException){}catch(System.ComponentModel.Win32Exception){}
                }
            }
        }
        return false;
    }
    static Version InstalledVersion(){
        // Both the .NET and Rust executables carry Windows version resources.
        var info=FileVersionInfo.GetVersionInfo(app);
        if(info.ProductName!="TaskFlex"||info.FileMajorPart<1)
            throw new InvalidOperationException("Couldn’t identify the installed TaskFlex version. Check the installation folder.");
        return new Version(info.FileMajorPart,info.FileMinorPart,info.FileBuildPart);
    }
    static void Install(){
#if UPDATE_TEST
        if(!File.Exists(Path.Combine(destination,".taskflex-sandbox")))
            throw new InvalidOperationException("Missing test directory marker.");
#endif
        if(!Environment.Is64BitOperatingSystem)throw new InvalidOperationException("TaskFlex needs 64-bit Windows.");
        if(Running())throw new InvalidOperationException("Quit the running taskbar in Startup and alerts, then try again.");
        Version existing=null;
        if(File.Exists(app)){
            existing=InstalledVersion();
            if(existing>new Version(version))throw new InvalidOperationException("A newer version of TaskFlex is already installed.");
        }
        var staging=Directory.CreateDirectory(Path.Combine(Path.GetTempPath(),"TaskFlexEngine-"+Guid.NewGuid().ToString("N")));
        string engine=Path.Combine(staging.FullName,"install.exe");
        try{
            using(var input=Resource("Engine"))
            using(var output=new FileStream(engine,FileMode.CreateNew,FileAccess.Write,FileShare.None))input.CopyTo(output);
            var start=new ProcessStartInfo(engine,"/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /DIR=\""+destination+"\""){
                WorkingDirectory=staging.FullName,UseShellExecute=false,CreateNoWindow=true};
            using(var process=Process.Start(start)){
                process.WaitForExit();
                if(process.ExitCode!=0||!File.Exists(app)||InstalledVersion()!=new Version(version)
                    ||!File.Exists(Path.Combine(destination,"TaskFlex.Settings.exe"))
                    ||!File.Exists(Path.Combine(destination,@"widgets\provider.pyc")))
                    throw new InvalidOperationException("Windows could not install TaskFlex. Check available space and close any running copy.");
            }
            if(existing!=null && existing<new Version(version)){
                File.WriteAllText(Path.Combine(destination,"previous-version.txt"),existing.ToString(3));
            }
        }finally{
            try{File.Delete(engine);staging.Delete();}catch(IOException){}catch(UnauthorizedAccessException){}
        }
    }
    static void Launch(){
        Process.Start(new ProcessStartInfo(app){
#if UPDATE_TEST
            Arguments="--render preferences-fixture restarted.json",
#endif
            WorkingDirectory=destination,UseShellExecute=false});
    }
    void ShowTerms(bool license){
        UI<Grid>("Welcome").Visibility=Visibility.Collapsed;
        UI<DockPanel>("Document").Visibility=Visibility.Visible;
        Text("DocumentTitle",license?"TaskFlex license":"Credits and third-party notices");
        var text=UI<TextBox>("DocumentText");
        using(var reader=new StreamReader(Resource(license?"License":"Notices")))text.Text=reader.ReadToEnd();
        text.ScrollToHome();text.Focus();
    }
    void Back(){
        UI<Grid>("Welcome").Visibility=Visibility.Visible;
        UI<DockPanel>("Document").Visibility=Visibility.Collapsed;
        UI<Button>("Action").Focus();
    }
    void State(string title,string details,string action,bool running){
        busy=running;Text("Heading",title);Text("Summary",details);
        UI<StackPanel>("Terms").Visibility=running||finished?Visibility.Collapsed:Visibility.Visible;
        UI<ProgressBar>("Progress").Visibility=running?Visibility.Visible:Visibility.Collapsed;
        UI<Button>("Action").Content=action;UI<Button>("Action").IsEnabled=!running;
        UI<Button>("Cancel").IsEnabled=!running;UI<Button>("Cancel").Content=finished?"Close":"Cancel";
    }
    void Done(){
        finished=true;State("TaskFlex is ready","Open TaskFlex to set up your taskbar and widgets. You can replay the welcome guide from Settings.","Open TaskFlex",false);
    }
    async void Start(){
        if(busy)return;
        if(finished){
            try{Launch();window.Close();}catch(Exception){Text("Summary","Windows could not launch TaskFlex. Try opening it from Start.");}
            return;
        }
        State("Installing TaskFlex","Setting up your taskbar, widgets and Start menu shortcut…","Installing…",true);
        try{await Task.Run((Action)Install);Done();}
        catch(Exception ex){State("Setup couldn’t finish",ex.Message,"Try again",false);}
    }
    void Build(){
        using(var stream=Resource("Layout"))window=(Window)XamlReader.Load(stream);
        UI<ProgressBar>("Progress").IsIndeterminate=SystemParameters.ClientAreaAnimation;
        using(var stream=Resource("Icon")){
            var decoder=new IconBitmapDecoder(stream,BitmapCreateOptions.PreservePixelFormat,BitmapCacheOption.OnLoad);
            UI<Image>("Logo").Source=decoder.Frames.First(f=>f.PixelWidth==128);
            window.Icon=decoder.Frames.First(f=>f.PixelWidth==32);
        }
        window.SourceInitialized+=delegate{
            int dark=1;DwmSetWindowAttribute(new System.Windows.Interop.WindowInteropHelper(window).Handle,20,ref dark,4);
        };
        UI<Image>("TaskbarShot").Source=Picture("Bar");
        UI<Button>("PrevSlide").Click+=delegate{ChangeSlide(-1);};
        UI<Button>("NextSlide").Click+=delegate{ChangeSlide(1);};
        ChangeSlide(0);
        Text("Location",@"Install location    %LocalAppData%\Programs\TaskFlex");
        Text("Version","TaskFlex "+version+"    ·    Windows x64");
        UI<Button>("Action").Click+=delegate{Start();};
        UI<Button>("Cancel").Click+=delegate{window.Close();};
        UI<Button>("License").Click+=delegate{ShowTerms(true);};
        UI<Button>("Notices").Click+=delegate{ShowTerms(false);};
        UI<Button>("Back").Click+=delegate{Back();};
        window.Closing+=(s,e)=>e.Cancel=busy;
        window.PreviewKeyDown+=(s,e)=>{
            if(e.Key!=Key.Escape||busy)return;
            if(UI<DockPanel>("Document").IsVisible)Back();else window.Close();
            e.Handled=true;
        };
        var area=SystemParameters.WorkArea;
        double scale=Math.Min(1,Math.Min((area.Width-30)/712,(area.Height-32)/608));
        if(scale<1){
            ((Grid)window.Content).LayoutTransform=new ScaleTransform(scale,scale);
            window.Width=696*scale+16;window.Height=568*scale+40;
        }
    }
    void Capture(string name){
        window.UpdateLayout();
        var view=(FrameworkElement)window.Content;
        var bmp=new RenderTargetBitmap((int)view.ActualWidth,(int)view.ActualHeight,96,96,PixelFormats.Pbgra32);
        bmp.Render(view);
        var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(bmp));
        using(var output=File.Create(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,name+".png")))png.Save(output);
    }
    [STAThread] static int Main(string[] args){
        bool update=args.Length==2&&args[0]=="--update";
        try{
            if(update||args.SequenceEqual(new[]{"--accept-license"})){
                if(update){
                    int pid;
                    if(!Int32.TryParse(args[1],out pid)||pid<1)return 2;
                    try{using(var process=Process.GetProcessById(pid)){
                        if(!process.WaitForExit(30000))throw new InvalidOperationException("TaskFlex is still closing. Try again in a moment.");
                    }}catch(ArgumentException){}
                    // TaskFlex's recovery process finishes restoring Explorer after the shell exits.
                    var wait=Stopwatch.StartNew();
                    while(UpdateBusy()){
                        if(wait.ElapsedMilliseconds>30000)throw new InvalidOperationException("TaskFlex is still closing. Try again later.");
                        System.Threading.Thread.Sleep(250);
                    }
                }
                Install();if(update)Launch();return 0;
            }
            var appHost=new Application();var setup=new Setup();setup.Build();
            if(args.SequenceEqual(new[]{"--preview"})){
                setup.window.ShowActivated=false;
                setup.window.ContentRendered+=delegate{
                    setup.Capture("setup");
                    Action<string> navigate=key=>setup.UI<Button>(key).RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
                    navigate("NextSlide");setup.Capture("setup-tokens");
                    navigate("NextSlide");setup.Capture("setup-focus");
                    navigate("NextSlide");navigate("PrevSlide");
                    if(setup.slide!=2)throw new Exception("Screenshot navigation failed.");
                    navigate("NextSlide");
                    setup.ShowTerms(true);setup.Capture("setup-license");setup.Back();
                    setup.ShowTerms(false);setup.Capture("setup-notices");setup.Back();
                    setup.State("Installing TaskFlex","Setting up your taskbar, widgets and Start menu shortcut…","Installing…",true);
                    setup.Capture("setup-installing");setup.Done();setup.Capture("setup-complete");setup.window.Close();
                };
            }
            return appHost.Run(setup.window);
        }catch(Exception ex){
#if !UPDATE_TEST
            if(update&&File.Exists(app)&&!Running())try{Launch();}catch(Exception){}
            if(args.Length==0||update)MessageBox.Show(ex.Message,"TaskFlex Setup",MessageBoxButton.OK,MessageBoxImage.Warning);
            else File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"setup-error.log"),ex.ToString());
#else
            File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"setup-error.log"),ex.ToString());
#endif
            return 1;
        }
    }
}
