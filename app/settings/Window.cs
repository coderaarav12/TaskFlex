using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading.Tasks;
using System.Runtime.InteropServices;
using System.Web.Script.Serialization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Obj=System.Collections.Generic.Dictionary<string,object>;

partial class TaskFlex {
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr handle,int attribute,ref int value,int size);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd,int command);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    void RaisePreferences(){
        if(prefs==null)return;
        var handle=new System.Windows.Interop.WindowInteropHelper(prefs).Handle;
        // Let Windows restore the pre-minimize state, including maximized windows.
        if(IsIconic(handle))ShowWindow(handle,9); // SW_RESTORE
        if(!checking)prefs.Activate();
    }
    readonly JavaScriptSerializer json=new JavaScriptSerializer();
    readonly string dir=AppDomain.CurrentDomain.BaseDirectory;
    Obj state;
    string[] catalog,categories;
    Dictionary<string,string[]> fields;
    StreamWriter output;
    bool busy;
    string connection="";
    string selectedGroup="All widgets";
    void LoadCatalog(){
        var groups=File.ReadAllLines(Path.Combine(dir,@"widgets\catalog.txt")).Select(l=>l.Split('|')).ToArray();
        catalog=groups.SelectMany(g=>g.Skip(1)).ToArray();
        categories=groups.SelectMany(g=>g.Skip(1).Select(k=>g[0])).ToArray();
        fields=json.Deserialize<Dictionary<string,string[]>>(File.ReadAllText(Path.Combine(dir,@"widgets\fields.json")));
    }
    [STAThread]
    static void Main(string[] args){
        if(args.Length==0){
            var shell=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"TaskFlex.exe");
            if(File.Exists(shell))System.Diagnostics.Process.Start(shell,"--settings");
            return;
        }
        if(args[0].StartsWith("--update-",StringComparison.Ordinal)){
            Environment.ExitCode=UpdateClient.Run(args);
            return;
        }
        if(args.Length!=1||args[0]!="--preferences")return;
        try {
            var app=new Application{ShutdownMode=ShutdownMode.OnExplicitShutdown};
            var window=new TaskFlex();
            window.LoadCatalog();
            window.output=new StreamWriter(Console.OpenStandardOutput(),new UTF8Encoding(false)){AutoFlush=true};
            window.checking=Environment.GetEnvironmentVariable("TASKFLEX_TEST")!=null;
            Task.Run(()=>{
                try{
                    using(var input=new StreamReader(Console.OpenStandardInput(),Encoding.UTF8)){
                        string line;
                        while((line=input.ReadLine())!=null){
                            string message=line;
                            app.Dispatcher.Invoke(new Action(()=>window.Receive(message)));
                        }
                    }
                }catch(IOException){}catch(TaskCanceledException){}catch(Exception e){if(window.checking)File.WriteAllText("settings-error.log",e.ToString());}
                finally{app.Dispatcher.BeginInvoke(new Action(app.Shutdown));}
            });
            app.Run();
        }catch(Exception e){
            if(Environment.GetEnvironmentVariable("TASKFLEX_TEST")!=null)File.WriteAllText("settings-error.log",e.ToString());
            Environment.ExitCode=1;
        }
    }
    void Send(string op,string key="",object value=null){
        if(busy)return;
        try{output.WriteLine(json.Serialize(new {op,key,value}));}catch(IOException){Application.Current.Shutdown();}
    }
    void Receive(string message){
        var next=json.Deserialize<Obj>(message);
        var previousUpdate=state==null?"":json.Serialize(Read("update"))+Get("general.automatic_updates");
        var connections=state==null?"":json.Serialize(new[]{state["connected"],state["profiles"]});
        var previousOrder=state==null?"":json.Serialize(state["order"]);
        var prevPlacement=state==null?"":Get("bar.edge")+Get("bar.reserve_space");
        var prevAccent=state==null?"":Get("look.accent")+Get("look.finish")+Get("look.glass")+StringValue("transparency");
        bool first=state==null,wasLight=light;
        state=next;
        light=!(bool)state["dark"];
        speedFactor=Get("look.speed")=="relaxed"?1.25:Get("look.speed")=="snappy"?.72:1;
        springy=Get("look.style")=="springy";
        var page=(string)state["page"];
        if(!first&&prefs!=null&&light!=wasLight)prefTheme();
        if(!first&&page!=null&&prefs!=null&&Object.Equals(Read("resume"),true)){
            // A general open is a request to resume, including unsaved edits and scroll position.
            RaisePreferences();
        }else if(first||page!=null){
            if(!first)RaisePreferences();
            connection=StringValue("target");
            GoPrefs(page??"Taskbar");
        }else if(prefs!=null){
            if(light!=wasLight||prefPage=="Appearance"&&prevAccent!=Get("look.accent")+Get("look.finish")+Get("look.glass")+StringValue("transparency")||prefPage=="Accounts"&&connections!=json.Serialize(new[]{state["connected"],state["profiles"]})||prefPage=="Layout"||prefPage=="Pinned apps"||prefPage=="Weather and feeds"||prefPage=="Startup and alerts"||prefPage=="Accounts"&&connection==""||prefPage=="Widget library"&&previousOrder!=json.Serialize(state["order"])||prefPage=="Taskbar"&&prevPlacement!=Get("bar.edge")+Get("bar.reserve_space"))
                Redraw();
            else if(prefPage=="About TaskFlex"&&previousUpdate!=json.Serialize(Read("update"))+Get("general.automatic_updates")){
                bool focused=updateAction!=null&&updateAction.IsKeyboardFocusWithin;
                Redraw();
                if(focused&&updateAction!=null&&updateAction.IsEnabled)updateAction.Focus();
            }
            else if(prefPage=="Accounts"&&statusLine!=null)statusLine.Text=StringValue("status");
        }
        if(checking&&next.ContainsKey("capture"))Capture((string)next["capture"]);
#if VERIFY_WINDOW
        if(first&&checking&&(bool)state["trial"]){
            string mode=Environment.GetEnvironmentVariable("TASKFLEX_ROUNDTRIP");
            if(mode=="5")ExerciseInteractions();
            if(mode=="4")ExerciseGuide();
            if(mode=="3")ExerciseMotion();
            if(mode=="1")ExerciseSettings();
            if(mode=="2"){
                File.WriteAllText("restart.txt",RoundtripMatches()&&light?"Settings survived restart":"Wrong settings on restart");
                prefs.Close();
            }
        }
#endif
    }
#if VERIFY_WINDOW
    async void ExerciseInteractions(){
        string logfile=Path.Combine(dir,"interactions.txt");
        Action<bool,string> check=(ok,label)=>{
            if(!ok)throw new Exception(label);
            File.AppendAllText(logfile,"OK "+label+Environment.NewLine);
        };
        Func<string,ComboBox> combo=name=>Find<ComboBox>(prefBody).First(b=>AutomationProperties.GetName(b)==name);
        Func<string,bool> flag=k=>Object.Equals(Read("test."+k),true);
        Action<string> click=name=>{
            var control=Find<Border>(prefBody).FirstOrDefault(b=>AutomationProperties.GetName(b)==name);
            if(control==null)throw new Exception("Missing "+name);
            control.RaiseEvent(new System.Windows.Input.MouseButtonEventArgs(System.Windows.Input.Mouse.PrimaryDevice,Environment.TickCount,System.Windows.Input.MouseButton.Left){RoutedEvent=UIElement.MouseLeftButtonUpEvent});
        };
        Func<string,Task> run=async name=>{Send("exercise",name);await Task.Delay(320);};
        try{
            await Task.Delay(500);
            GoPrefs("About TaskFlex");
            prefs.Width=720;
            await Task.Delay(320);
            Func<System.Windows.Controls.Primitives.ToggleButton> automatic=()=>Find<System.Windows.Controls.Primitives.ToggleButton>(prefBody).First(b=>AutomationProperties.GetName(b)=="Automatic updates");
            check(Find<Image>(prefBody).Any(i=>i.Source!=null&&i.Source==prefs.Icon&&i.ActualWidth==48),"About uses the bundled TaskFlex logo");
            check(automatic().IsChecked==true&&AutomationProperties.GetName(updateAction)=="View releases","About defaults to automatic updates and prevents installation in trial mode");
            automatic().IsChecked=false;
            await Task.Delay(320);
            check(Get("general.automatic_updates")=="False","Automatic updates can be turned off");
            automatic().IsChecked=true;
            await Task.Delay(320);
            check(Get("general.automatic_updates")=="True","Automatic updates can be restored");
            click("Licenses and credits");
            check(showCredits&&Find<Border>(prefBody).Any(b=>AutomationProperties.GetName(b)=="TaskFlex license"),"Expandable credits");
            click("Licenses and credits");
            var savedUpdate=state["update"];
            var simulated=new Obj{{"installed",true},{"current","1.1.1"},{"version","1.2.0"},{"checked",1798660800L},{"error","The signature could not be verified. Nothing was installed."}};
            foreach(var width in new[]{720,1060}){
                prefs.Width=width;
                await Task.Delay(200);
                state["update"]=simulated;
                foreach(var phase in new[]{"Idle","Checking","Current","Available","Downloading","Ready","Installing","Failed"}){
                    simulated["phase"]=phase;
                    Redraw();
                    prefs.UpdateLayout();
                    var action=AutomationProperties.GetName(updateAction);
                    var right=updateAction.TranslatePoint(new Point(0,0),prefBody).X+updateAction.ActualWidth;
                    check(updateStatus.ActualWidth>60&&updateAction.ActualWidth>75&&right<=prefBody.ActualWidth+1&&
                        updateAction.IsEnabled==(phase!="Checking"&&phase!="Downloading"&&phase!="Installing")&&
                        (phase!="Ready"||action=="Install and restart")&&(phase!="Current"||action=="Check for updates"),
                        "About "+width+" "+phase+" / "+action);
                    if(Environment.GetEnvironmentVariable("TASKFLEX_VERIFY_ABOUT")=="1"&&
                        ((width==720&&phase=="Ready")||(width==1060&&phase=="Current")))SaveView("about-"+phase.ToLowerInvariant());
                }
                state["update"]=savedUpdate;
            }
            GoPrefs("Appearance");
            prefs.Width=768;
            await Task.Delay(250);
            check(!Find<Slider>(prefBody).Any(),"Appearance starts collapsed");
            combo("Taskbar effect").SelectedItem="Glass";
            await Task.Delay(320);
            click("Customize");
            await Task.Delay(200);
            check(Get("look.finish")=="glass"&&Get("look.glass")=="live"&&Find<Slider>(prefBody).Count()==3,"Glass details expand");
            prefs.WindowState=WindowState.Minimized;
            await Task.Delay(350);
            check(prefs.WindowState==WindowState.Minimized,"Settings minimized");
            await run("resume");
            check(prefs.WindowState!=WindowState.Minimized&&prefPage=="Appearance"&&customizeAppearance,"Settings restored with same page");
            click("Customize");
            GoPrefs("Taskbar");
            await run("away");
            combo("Placement").SelectedItem="Floating";
            await Task.Delay(600);
            check((string)combo("Automatically hide TaskFlex").SelectedItem=="Always"&&Get("bar.hide")=="always","Floating selects Always");
            await run("read");
            check(StringValue("test.side")=="Gone","Floating hidden");
            await run("edge"); await run("read");
            check(StringValue("test.side")=="Here","Edge reveal");
            await run("away");
            check(StringValue("test.side")=="Gone","Hides again on leave");
            combo("Placement").SelectedItem="Docked";
            await Task.Delay(540);
            check(Get("bar.hide")=="never","Docked preference restored");
            await run("drag");
            check(flag("stacking"),"Drag target");
            await run("drop");
            check(Items("cfg.bar.stacks").Length==1,"Drop creates stack");
            GoPrefs("Layout");
            await Task.Delay(250);
            click("Separate Memory stack");
            await Task.Delay(450);
            check(Items("cfg.bar.stacks").Length==0,"Separate built-in stack");
            click("Stack Processor");click("Add Memory");
            await Task.Delay(420);
            check(Items("cfg.bar.stacks").Length==1,"Stack from settings");
            click("Separate Processor stack");
            await Task.Delay(400);
            await run("click");check(flag("cpu"),"Click opens widget");
            await run("close");await run("pin");
            check(flag("pinned"),"Closed app stays pinned");
            await run("unpin");check(!flag("pinned"),"Unpin");
            await run("plans");await run("wheel");
            check(Convert.ToDouble(Read("test.scroll"))>0,"AI accounts scroll on wheel");
            await run("close");await run("notifications");
            check(flag("notes"),"Notification shortcut opens TaskFlex");
            await run("close");await run("focus");check(flag("quiet"),"Focus silences alerts");
            await run("pause");check(flag("timer")&&!flag("quiet"),"Pause focus");
            await run("pause");check(flag("quiet"),"Resume focus");
            await run("stop");check(!flag("timer")&&!flag("quiet"),"End focus");
            await run("startup");
            check(flag("changes"),"An upgrade opens What's new");
            Send("testGuide","Got it");
            await Task.Delay(500);
            await run("startup");
            check(!flag("guide")&&Get("general.seen_version")=="1.1.1","Changelog dismissed once per version");
            await run("new");
            check(flag("guide")&&!flag("changes"),"Fresh profile opens the guide");
            foreach(var label in new[]{"Continue","Continue","Transparent","Brushed metal","Solid","Glass","Floating","Continue","Finish"}){
                await Task.Delay(450);
                Send("testGuide",label);
                await Task.Delay(200);
                if(new[]{"Transparent","Brushed metal","Solid","Glass"}.Contains(label))
                    check(Get("look.finish")==label.ToLowerInvariant().Replace(" ","-"),"Guide "+label);
            }
            await run("read");check(!flag("guide")&&Get("bar.hide")=="always","Guide completes and enables auto-hide");
            File.WriteAllText(Path.Combine(dir,"result.txt"),"PASS");
        }catch(Exception ex){File.WriteAllText(Path.Combine(dir,"result.txt"),"FAIL "+ex.ToString());}
        finally{prefs.Close();}
    }
    async void ExerciseGuide(){
        await Task.Delay(400);
        Send("guide");
        File.WriteAllText("guide.txt","started");
        foreach(var step in new[]{"Continue","Network","Continue","Floating","Continue","Finish","Replay"}){
            await Task.Delay(850);
            if(step=="Replay"){
                GoPrefs("About TaskFlex");
                Send("guide");
            }else Send("testGuide",step);
        }
        await Task.Delay(1200);
        Send("closePreview");
        prefs.Close();
    }
    async void ExerciseMotion(){
        await Task.Delay(490);
        try{
            var button=Find<Border>(prefBody).First(b=>AutomationProperties.GetName(b)=="Personalize");
            var zoom=(ScaleTransform)button.RenderTransform;
            var device=System.Windows.Input.Mouse.PrimaryDevice;
            Func<RoutedEvent,System.Windows.Input.MouseButtonEventArgs> pointer=evt=>new System.Windows.Input.MouseButtonEventArgs(device,Environment.TickCount,System.Windows.Input.MouseButton.Left){RoutedEvent=evt};
            button.RaiseEvent(pointer(UIElement.PreviewMouseLeftButtonDownEvent));
            await Task.Delay(90);
            double down=zoom.ScaleX;
            button.RaiseEvent(pointer(UIElement.PreviewMouseLeftButtonUpEvent));
            await Task.Delay(230);
            double up=zoom.ScaleX;
            customizeAppearance=true;
            GoPrefs("Appearance");
            await Task.Delay(70);
            var flow=(TranslateTransform)prefBody.RenderTransform;
            double y=flow==null?0:flow.Y;
            await Task.Delay(250);
            var toggle=Find<System.Windows.Controls.Primitives.ToggleButton>(prefBody).First(b=>AutomationProperties.GetName(b)=="Glossy highlights");
            toggle.IsChecked=false;
            await Task.Delay(240);
            toggle.IsChecked=true;
            await Task.Delay(260);
            var status=String.Format("Press {0:F3}, release {1:F3}, page offset {2:F3}, gloss {3}",down,up,y,Get("look.glossy"));
            if(down>=1||Math.Abs(up-1)>.01||Get("look.glossy")!="True")throw new Exception(status);
            File.WriteAllText("motion.txt",status);
            await Task.Delay(250);
            Send("preview");
            await Task.Delay(1150);
            Send("closePreview");
            await Task.Delay(530);
            Send("testReveal");
            await Task.Delay(850);
            Send("set","look.glass","wallpaper");
            await Task.Delay(850);
            Send("set","look.glass","solid");
            await Task.Delay(850);
            Send("set","look.glass","live");
            await Task.Delay(850);
        }catch(Exception e){File.WriteAllText("motion.txt","ERROR "+e.ToString());}
        prefs.Close();
    }
    bool RoundtripMatches(){
        return Get("look.theme")=="light" && Get("look.accent")=="windows" && Get("bar.layout")=="split"
            && Get("search.list")=="True" && Get("search.tall")=="True" && Get("home.focus_minutes")=="45"
            && Get("look.dynamic_wallpaper")=="True" && Get("look.finish")=="brushed-metal" && Math.Abs(Convert.ToDouble(Read("cfg.look.bar_transparency"))-.28)<.001
            && Math.Abs(Convert.ToDouble(Read("cfg.look.panel_transparency"))-.13)<.001 && Get("bar.collapse_apps")=="False"
            && Get("general.alt_tab")=="False" && Get("bar.spacing")=="2" && Items("order").Cast<Obj>().Any(o=>((string)o["name"]).Contains("Pomodoro / Stopwatch"));
    }
    async void ExerciseSettings(){
        await Task.Delay(450);
        try{
            Action<string,string> change=(title,v)=>{
                var target=Find<ComboBox>(prefBody).First(b=>AutomationProperties.GetName(b)==title);
                target.SelectedItem=v;
            };
            GoPrefs("Taskbar");
            foreach(string title in new[]{"Collapse apps","Alt + Tab"}){
                Find<System.Windows.Controls.Primitives.ToggleButton>(prefBody).First(b=>AutomationProperties.GetName(b)==title).IsChecked=false;
                await Task.Delay(120);
            }
            GoPrefs("Live wallpapers");
            Find<System.Windows.Controls.Primitives.ToggleButton>(prefBody).First(b=>AutomationProperties.GetName(b)=="Keep glass in motion").IsChecked=true;
            await Task.Delay(180);
            GoPrefs("Start menu");
            change("App view","List");
            change("Orientation","Tall");
            await Task.Delay(250);
            GoPrefs("Home panel");change("Session length","45 min");
            await Task.Delay(250);
            GoPrefs("Layout");change("Spacing","Wide");
            await Task.Delay(180);
            change("Layout style","Split");
            await Task.Delay(180);
            customizeAppearance=true;
            GoPrefs("Appearance");
            change("Taskbar effect","Brushed metal");
            await Task.Delay(150);
            foreach(string title in new[]{"Taskbar transparency","Panel transparency"}){
                var slider=Find<Slider>(prefBody).First(b=>AutomationProperties.GetName(b)==title);
                slider.Value=title=="Taskbar transparency"?28:13;
                slider.RaiseEvent(new System.Windows.Input.MouseButtonEventArgs(System.Windows.Input.Mouse.PrimaryDevice,Environment.TickCount,System.Windows.Input.MouseButton.Left){RoutedEvent=UIElement.PreviewMouseLeftButtonUpEvent});
                await Task.Delay(140);
            }
            change("Accent source","Windows");
            await Task.Delay(180);
            change("Theme","Light");
            await Task.Delay(250);
            GoPrefs("Widget library");
            prefSearch.Text="stopwatch";
            await Task.Delay(150);
            var widget=Find<System.Windows.Controls.Primitives.ToggleButton>(prefBody).First(b=>AutomationProperties.GetName(b)=="Stopwatch");
            widget.IsChecked=true;
            await Task.Delay(400);
            Send("stack","Stopwatch","Pomodoro");
            await Task.Delay(400);
            if(!RoundtripMatches())throw new Exception("Configuration roundtrip failed");
            File.WriteAllText("roundtrip.txt","Settings changes reached the shell");
        }catch(Exception e){File.WriteAllText("roundtrip.txt",e.ToString());}
        prefs.Close();
    }
#endif
    static IEnumerable<T> Find<T>(DependencyObject root) where T:DependencyObject {
        if(root is T)yield return (T)root;
        for(int i=0;i<VisualTreeHelper.GetChildrenCount(root);i++)
            foreach(var child in Find<T>(VisualTreeHelper.GetChild(root,i)))yield return child;
    }
    async void Capture(string name){
        await Task.Delay(350);
        if(prefs==null||!System.Text.RegularExpressions.Regex.IsMatch(name,"^[a-z-]+$"))return;
        if(name=="hardware"){selectedGroup="Hardware";Redraw();await Task.Delay(160);}
        if(name=="lively-ready"||name=="lively-light"){
            livelyTool=@"C:\Program Files\Lively Wallpaper\Lively.exe";
            chosenVideo=@"C:\Sample\Aurora over water.mp4";
            Redraw();
            Find<ComboBox>(prefBody).First(b=>AutomationProperties.GetName(b)=="Display").SelectedItem="Monitor 1";
            ControlLively("apply");
            await Task.Delay(180);
        }
        if(name=="lively-small"){
            prefs.Width=734;prefs.Height=528;
            prefScroll.ScrollToBottom();await Task.Delay(190);
        }
        if(name=="narrow"){selectedGroup="All widgets";}
        if(name=="narrow"){prefs.Width=734;prefs.Height=528;prefSearch.Text="timer";await Task.Delay(180);}
        SaveView(name);
        Send("captured",name);
    }
    void SaveView(string name){
        prefs.UpdateLayout();
        var bmp=new RenderTargetBitmap((int)Math.Ceiling(prefs.ActualWidth),(int)Math.Ceiling(prefs.ActualHeight),96,96,PixelFormats.Pbgra32);
        bmp.Render(prefs);
        var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(bmp));
        using(var f=File.Create(Path.Combine(dir,"settings-"+name+".png")))png.Save(f);
    }
    void Redraw(){
        if(prefs==null)return;
        var offset=prefScroll.VerticalOffset;
        busy=true;
        try{RenderPrefs();prefScroll.ScrollToVerticalOffset(offset);}finally{busy=false;}
    }
    object Read(string path){
        object part=state;
        foreach(var k in path.Split('.')){
            var dict=part as Obj;
            if(dict==null||!dict.TryGetValue(k,out part))return null;
        }
        return part;
    }
    string StringValue(string path){return Convert.ToString(Read(path),System.Globalization.CultureInfo.InvariantCulture);}
    static object[] AsList(object value){
        var list=value as System.Collections.IEnumerable;
        return list==null?new object[0]:list.Cast<object>().ToArray();
    }
    object[] Items(string path){return AsList(Read(path));}
    string Get(string key){return StringValue("cfg."+key);}
    void Toggle(string glyph,string title,string key,string detail=""){
        PrefRow(glyph,title,detail,PrefToggle(title,(bool)Read("cfg."+key),on=>Send("set",key,on)));
    }
    void Choice(string glyph,string title,string key,string values,string labels,string detail=""){
        var keys=values.Split('|');var names=labels.Split('|');
        int i=Array.FindIndex(keys,s=>String.Equals(s,Get(key),StringComparison.OrdinalIgnoreCase));
        var box=PrefChoice(title,names,i>=0?names[i]:Get(key),choice=>{
            int ix=Array.IndexOf(names,choice);
            if(ix<0)return;
            string raw=keys[ix];
            object old=Read("cfg."+key);
            object val=old is bool?(object)Boolean.Parse(raw):old is int||old is long?(object)Int32.Parse(raw):raw;
            Send("set",key,val);
        });
        PrefRow(glyph,title,detail,box);
    }
    void Level(string title,string key,double min,double max,double factor,string suffix){
        var line=new DockPanel{Width=202};
        var text=PrefText("",13,false,true);text.Width=52;text.TextAlignment=TextAlignment.Right;
        DockPanel.SetDock(text,Dock.Right);line.Children.Add(text);
        var slider=new Slider{Minimum=min,Maximum=max,Value=Math.Round(Convert.ToDouble(Read("cfg."+key))*factor),TickFrequency=1,IsSnapToTickEnabled=true,IsMoveToPointEnabled=true,VerticalAlignment=VerticalAlignment.Center};
        StyleLevel(slider,title);
        line.Children.Add(slider);text.Text=slider.Value+suffix;
        slider.ValueChanged+=delegate{text.Text=slider.Value+suffix;};
        CommitLevel(slider,()=>Send("set",key,slider.Value/factor));
        PrefRow("\uE91B",title,"",line);
    }
    Border Command(string glyph,string name,Action action){
        var b=PrefButton(PrefIcon(glyph,14),name,action);b.Width=34;b.Height=34;b.ToolTip=name;return b;
    }
    TextBox Entry(string name,string value=""){
        var box=new TextBox{Text=value,Height=33,Width=156,Padding=new Thickness(8,0,8,0),FontSize=13,VerticalContentAlignment=VerticalAlignment.Center,Background=PrefHover,Foreground=ink,CaretBrush=ink,BorderBrush=PrefStroke};
        AutomationProperties.SetName(box,name);
        return box;
    }
    void Edit(string glyph,string title,string value,Action<string> submit,string description=""){
        var p=new StackPanel{Orientation=Orientation.Horizontal};
        var t=Entry(title,value);p.Children.Add(t);
        p.Children.Add(Command("\uE73E","Apply "+title,()=>submit(t.Text.Trim())));
        t.KeyDown+=(s,e)=>{if(e.Key==System.Windows.Input.Key.Enter){e.Handled=true;submit(t.Text.Trim());}};
        PrefRow(glyph,title,description,p);
    }
    TextBlock Note(string text){
        var label=PrefText(text,13,false,true);label.TextWrapping=TextWrapping.Wrap;label.Margin=new Thickness(2,7,12,10);prefBody.Children.Add(label);return label;
    }
}
