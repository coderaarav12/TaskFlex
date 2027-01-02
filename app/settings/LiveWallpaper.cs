using System;
using System.IO;
using System.Linq;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Automation;
using System.Threading.Tasks;
using Microsoft.Win32;
using Forms=System.Windows.Forms;

partial class TaskFlex {
    // A custom install is selected explicitly for this Settings session.
    // Never start a program named in preferences or use a shell command.
    string livelyTool;
    string chosenVideo;
    int targetMonitor;
    string playbackMessage="";
    bool sendingWallpaper;

    static string FindLively(){
        foreach(string folder in new[]{
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),"Lively Wallpaper"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86),"Lively Wallpaper"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Lively Wallpaper")
        }){
            var file=Path.Combine(folder,"Lively.exe");
            if(File.Exists(file))return file;
        }
        return null;
    }
    Border WallpaperButton(string name,Action action,bool enabled=true,bool primary=false){
        var text=PrefText(name,13,true);
        text.HorizontalAlignment=HorizontalAlignment.Center;
        if(primary&&enabled)text.Foreground=PrefBase;
        var face=new Border{Child=text,Background=primary&&enabled?PrefAccent:PrefHover,CornerRadius=new CornerRadius(5)};
        var button=PrefButton(face,name,action);
        face.Padding=new Thickness(15,7,15,7);
        button.IsEnabled=enabled;
        button.Opacity=enabled?1:.48;
        return button;
    }
    void SelectLively(){
        var dialog=new OpenFileDialog{
            Title="Select your installed Lively application or command utility",
            Filter="Lively controls|Lively.exe;livelycu.exe",CheckFileExists=true
        };
        if(dialog.ShowDialog(prefs)!=true)return;
        if(!LiveCommands.IsController(dialog.FileName)){
            playbackMessage="Choose Lively.exe or livelycu.exe from your Lively installation.";
        }else{
            livelyTool=dialog.FileName;
            playbackMessage="Ready to send requests to Lively.";
        }
        Redraw();
    }
    void SelectVideo(){
        var dialog=new OpenFileDialog{
            Title="Choose a local video",Filter="Video files|*.mp4;*.webm;*.mkv;*.mov",CheckFileExists=true
        };
        if(dialog.ShowDialog(prefs)!=true)return;
        if(!LiveCommands.IsVideo(dialog.FileName)){
            playbackMessage="Select an MP4, WebM, MKV or MOV file on this PC.";
        }else{
            chosenVideo=dialog.FileName;
            playbackMessage="Choose Apply to import this video into Lively.";
        }
        Redraw();
    }
    async void ControlLively(string action){
        if(sendingWallpaper)return;
        string tool=livelyTool;
        string path=chosenVideo;
        int display=targetMonitor;
        sendingWallpaper=true;
        try{
            if(!LiveCommands.IsController(tool)||(!checking&&!File.Exists(tool)))
                throw new InvalidOperationException("Locate Lively before sending a request.");
            if(action=="apply"&&!checking&&!File.Exists(path))
                throw new InvalidOperationException("Select an existing video first.");
            if((action=="apply"||action=="close")&&display>Forms.Screen.AllScreens.Length)
                throw new InvalidOperationException("The display list changed. Choose a display again.");
            string args=LiveCommands.Arguments(action,path,display);
            playbackMessage="Sending request to Lively…";
            Redraw();
            if(checking){
                File.WriteAllText(Path.Combine(dir,"wallpaper-command.txt"),args);
            }else{
                int? exit=await Task.Run(()=> {
                    var start=new ProcessStartInfo(tool,args){
                        WorkingDirectory=Path.GetDirectoryName(tool),
                        UseShellExecute=false,CreateNoWindow=true
                    };
                    using(var p=Process.Start(start)){
                        return p.WaitForExit(2000)?(int?)p.ExitCode:null;
                    }
                });
                if(exit.HasValue&&exit.Value!=0)throw new InvalidOperationException("Lively returned an error. Open Lively and check the selected display.");
            }
            playbackMessage=action=="apply"?"Video sent to Lively. Check your desktop for playback.":
                action=="close"?"Close request sent to Lively.":"Playback request sent to Lively.";
        }catch(InvalidOperationException ex){playbackMessage=ex.Message;}
        catch(Exception){playbackMessage="Couldn’t start Lively. Check the installation and try again.";}
        finally{
            sendingWallpaper=false;
            if(prefs!=null&&prefPage=="Live wallpapers")Redraw();
        }
    }
    void LivePage(){
        if(!checking&&!File.Exists(livelyTool))livelyTool=FindLively();
        bool ready=!String.IsNullOrEmpty(livelyTool)&&(checking||File.Exists(livelyTool));
        bool enabled=ready&&!sendingWallpaper;
        var options=Enumerable.Range(1,Math.Max(1,Forms.Screen.AllScreens.Length)).Select(n=>"Monitor "+n).ToArray();
        if(targetMonitor>options.Length)targetMonitor=0;
        string[] screens=new[]{"Primary display"}.Concat(options).ToArray();
        PrefSection("Wallpaper service");
        var setup=new StackPanel{Orientation=Orientation.Horizontal};
        setup.Children.Add(WallpaperButton(ready?"Change…":"Locate…",SelectLively,!sendingWallpaper));
        if(!ready){
            var download=WallpaperButton("Get Lively",()=>{
                if(checking)return;
                try{Process.Start(new ProcessStartInfo("https://github.com/lively-community/lively/releases/latest"){UseShellExecute=true});}
                catch{playbackMessage="Couldn’t open the download page.";Redraw();}
            },true,true);
            download.ToolTip="Open Lively’s official download page in your browser.";
            download.Margin=new Thickness(7,0,0,0);
            setup.Children.Add(download);
        }
        PrefRow("\uE774","Lively Wallpaper",ready?"Using "+Path.GetFileName(livelyTool)+" for this session.":"Install the optional player or locate your copy.",setup);
        PrefSection("Video and display");
        PrefRow("\uE714","Video file",chosenVideo==null?"MP4, WebM, MKV or MOV. Lively imports the file when you apply it.":Path.GetFileName(chosenVideo),
            WallpaperButton("Browse…",SelectVideo,!sendingWallpaper));
        PrefRow("\uE7F4","Display","Monitor numbers follow Lively’s display order.",
            PrefChoice("Display",screens,screens[targetMonitor],s=>{targetMonitor=Math.Max(0,Array.IndexOf(screens,s));playbackMessage="";Redraw();}));
        PrefRow("\uE91B","Set live wallpaper",!ready?"Connect Lively first.":chosenVideo==null?"Choose a video first.":"Apply the selected video to this display.",
            WallpaperButton("Apply",()=>ControlLively("apply"),enabled&&chosenVideo!=null,true));
        var playback=new StackPanel{Orientation=Orientation.Horizontal};
        playback.Children.Add(WallpaperButton("Pause",()=>ControlLively("pause"),enabled));
        var resume=WallpaperButton("Resume",()=>ControlLively("resume"),enabled);
        resume.Margin=new Thickness(7,0,0,0);
        playback.Children.Add(resume);
        PrefRow("\uE768","Playback","Affects all Lively wallpapers.",playback);
        PrefRow("\uE711","Remove live wallpaper","Choose a numbered monitor to close its wallpaper.",
            WallpaperButton("Remove",()=>ControlLively("close"),enabled&&targetMonitor>0));
        if(playbackMessage.Length>0){
            var status=Note(playbackMessage);
            AutomationProperties.SetLiveSetting(status,AutomationLiveSetting.Polite);
        }
        PrefSection("Taskbar");
        Toggle("\uE790","Keep glass in motion","look.dynamic_wallpaper","Keep Live glass moving on Windows 11. This may use more GPU power.");
        if(Get("look.glass")!="live")Note("Choose Live under Appearance → Background for moving glass. Solid and Wallpaper keep their current finish.");
        Note("Lively runs separately. Set battery and full-screen playback rules in Lively.");
    }
}
