using System;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using Obj=System.Collections.Generic.Dictionary<string,object>;

partial class TaskFlex {
    void ReadNotice(string file){
        var path=System.IO.Path.Combine(dir,file);
        if(System.IO.File.Exists(path))System.Diagnostics.Process.Start("notepad.exe","\""+path+"\"");
    }
    void MonitorPreview(){
        bool top=Get("bar.edge")=="top",docked=(bool)Read("cfg.bar.reserve_space");
        var overview=new DockPanel{Margin=new Thickness(0,0,0,12)};
        var monitor=new Grid{Width=125,Height=72,ClipToBounds=true};
        var bg=new Border{CornerRadius=new CornerRadius(6),Background=new LinearGradientBrush(light?Color.FromRgb(175,210,254):Color.FromRgb(43,74,115),light?Color.FromRgb(188,170,238):Color.FromRgb(63,48,104),45)};
        monitor.Children.Add(bg);
        var mini=new Border{VerticalAlignment=top?VerticalAlignment.Top:VerticalAlignment.Bottom,Background=ColorOf(light?"#F1F5F9":"#1D2029"),Margin=new Thickness(docked?0:6),Height=10,CornerRadius=new CornerRadius(docked?0:4)};
        var iconsLine=new StackPanel{Orientation=Orientation.Horizontal,HorizontalAlignment=HorizontalAlignment.Center};mini.Child=iconsLine;
        foreach(string c in new[]{"#49A4FF","#FFD16C","#57C5DD","#C8A2F3","#85E3AC"})
            iconsLine.Children.Add(new Border{Background=ColorOf(c),Width=5,Height=5,CornerRadius=new CornerRadius(1),Margin=new Thickness(1.5,0,1.5,0)});
        monitor.Children.Add(mini);overview.Children.Add(monitor);
        var summary=new StackPanel{VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(18,0,15,0)};
        summary.Children.Add(PrefText("Primary display",16,true));
        var display=System.Windows.Forms.Screen.PrimaryScreen.Bounds;
        summary.Children.Add(PrefText(display.Width+" × "+display.Height+"   ·   "+(top?"Top":"Bottom")+"   ·   "+(docked?"Docked":"Floating"),13,false,true));
        var link=PrefText("Personalize",14);link.Foreground=PrefAccent;link.Margin=new Thickness(6);
        var customize=PrefButton(link,"Personalize",()=>GoPrefs("Appearance"));customize.HorizontalAlignment=HorizontalAlignment.Right;customize.VerticalAlignment=VerticalAlignment.Center;
        DockPanel.SetDock(customize,Dock.Right);overview.Children.Add(customize);overview.Children.Add(summary);prefBody.Children.Add(overview);
        PrefSection("Position and size");
    }
    bool customizeAppearance;
    void ShowPrefPage(){
        switch(prefPage){
            case "Live wallpapers":LivePage();break;
            case "General":
                var langs=Items("languages").Cast<Obj>().ToArray();
                Choice("\uE774","Shell language","general.language","auto|"+String.Join("|",langs.Select(x=>(string)x["code"])),"Like Windows|"+String.Join("|",langs.Select(x=>(string)x["name"])));
                Edit("\uE77B","Display name",Get("general.name"),s=>Send("set","general.name",s));
                Choice("\uE823","Clock format","general.clock","auto|h24|h12","Automatic|24 hour|12 hour");
                Toggle("\uE787","Week starts on Monday","general.week_starts_monday");
                Toggle("\uE7FC","Step aside for games","games.step_aside","Hide the bar in full-screen games.");
                PrefRow("\uE713","Taskbar behavior","",null,SettingsPanel);
                PrefRow("\uEA8F","Startup and alerts","",null,()=>GoPrefs("Startup and alerts"));
                break;
            case "Taskbar":
                MonitorPreview();
                Choice("\uE737","Placement","bar.reserve_space","true|false","Docked|Floating","Floating turns on automatic hiding.");
                Choice("\uE70E","Automatically hide TaskFlex","bar.hide","never|covered|always","Never|When covered|Always","Move to the screen edge to show it again.");
                Choice("\uE7F4","Screen edge","bar.edge","top|bottom","Top|Bottom");
                Choice("\uE8A9","Taskbar size","general.size","small|normal|large|larger","Small|Medium|Large|Larger");
                Level("App icon size","bar.icon_size",16,32,1," px");
                Toggle("\uE8B7","Collapse apps","bar.collapse_apps","Show running apps and TaskFlex pins. Right-click a Start icon to pin it to the taskbar.");
                PrefSection("Taskbar behavior");
                Toggle("\uECAA","Hide the Windows taskbar","general.replace_taskbar",(bool)state["trial"]?"Test mode keeps Windows visible. Launch TaskFlex normally to use these options.":"Restore the Windows taskbar when TaskFlex closes.");
                Toggle("\uE765","Windows key","general.win_key","Open TaskFlex Start and use TaskFlex taskbar shortcuts.");
                Toggle("\uE7C4","Alt + Tab","general.alt_tab","Switch between open windows with TaskFlex.");
                PrefRow("\uE765","All shortcuts","",null,()=>GoPrefs("Shortcuts"));
                Toggle("\uE8A7","Floating panels","bar.floating_panels","Open panels without moving icons on the bar.");
                Toggle("\uE8B5","Show window previews","bar.previews");
                Toggle("\uE74A","Lift app icons on hover","bar.magnify");
                Toggle("\uE8D2","Show app names on hover","bar.labels");
                Toggle("\uE8BB","Middle-click to close an app","bar.middle_click_closes","Closes all its windows.");
                PrefSection("Multiple displays");
                Toggle("\uE7F4","Show on every display","bar.all_screens");
                Choice("\uE8A9","Open apps","bar.apps_on","everywhere|main-and-own|own","All displays|All on main|Only its own");
                PrefRow("\uE71D","Layout and widget stacks","Group widgets, change their order or set automatic rotation.",null,Editor);
                PrefRow("\uE70E","Choose tray icons","",null,()=>Send("tray"));
                break;
            case "Appearance":
                PrefSection("Color and material");
                Choice("\uE790","Theme","look.theme","dark|light|auto","Dark|Light|Like Windows");
                string finish=Get("look.finish");
                Choice("\uE91B","Taskbar effect","look.finish","glass|transparent|brushed-metal|solid","Glass|Transparent|Brushed metal|Solid",
                    Object.Equals(Read("transparency"),false)?"Windows transparency is off. The bar uses a solid background.":"");
                var arrow=Chevron();
                arrow.RenderTransformOrigin=new Point(.5,.5);
                arrow.RenderTransform=new RotateTransform(customizeAppearance?-90:90);
                var custom=PrefRow("\uE9E9","Customize","Adjust transparency, colors and motion.",arrow,()=>{
                    customizeAppearance=!customizeAppearance;
                    Redraw();
                    var button=Find<Border>(prefBody).FirstOrDefault(b=>System.Windows.Automation.AutomationProperties.GetName(b)=="Customize");
                    if(button!=null)button.Focus();
                });
                System.Windows.Automation.AutomationProperties.SetHelpText(custom.Child,customizeAppearance?"Expanded":"Collapsed");
                if(customizeAppearance){
                    PrefSection("Material");
                    if(finish=="glass"){
                        Choice("\uE91B","Glass background","look.glass","live|wallpaper","Live|Wallpaper","Blur the desktop or use your wallpaper.");
                        Level("Glass tint","look.tint",30,95,100,"%");
                    }else{
                        Choice("\uE91B","Panel background","look.glass","live|wallpaper|solid","Live|Wallpaper|Solid");
                    }
                    if(finish!="transparent")Level("Taskbar transparency","look.bar_transparency",0,100,100,"%");
                    Level("Panel transparency","look.panel_transparency",0,70,100,"%");
                    if(finish=="glass"||finish=="brushed-metal")Toggle("\uE734","Glossy highlights","look.glossy","Add a soft reflection along the upper edge.");
                    PrefSection("Color and text");
                    string accent=Get("look.accent");
                    PrefRow("\uE2B1","Accent source","",PrefChoice("Accent source",new[]{"Wallpaper","Windows","Custom"},accent==""?"Wallpaper":accent=="windows"?"Windows":"Custom",v=>Send("set","look.accent",v=="Wallpaper"?"":v=="Windows"?"windows":accent.StartsWith("#")?accent:"#A78BFA")));
                    var colors=new StackPanel{Orientation=Orientation.Horizontal};
                    foreach(string color in new[]{"#7AA2F7","#A78BFA","#F472B6","#FB7185","#FB923C","#FACC15","#4ADE80","#2DD4BF"}){
                        var chip=new Border{Width=23,Height=23,CornerRadius=new CornerRadius(12),Background=ColorOf(color),BorderBrush=ink,BorderThickness=new Thickness(Get("look.accent").Equals(color,StringComparison.OrdinalIgnoreCase)?2:0)};
                        var button=PrefButton(chip,color,()=>Send("set","look.accent",color));button.Width=29;button.ToolTip=color;colors.Children.Add(button);
                    }
                    colors.Children.Add(Command("\uE2B1","Pick on screen",()=>Send("color")));
                    PrefRow("\uE2B1","Accent color","Choose a swatch or sample your screen.",colors);
                    Edit("\uE771","Custom accent",Get("look.accent"),s=>Send("set","look.accent",s),"Enter a color in #RRGGBB format.");
                    Edit("\uE8D2","Typeface",Get("look.font"),s=>Send("set","look.font",s),"Leave blank for the system font.");
                    PrefSection("Motion");
                    Choice("\uE945","Character","look.style","springy|calm","Springy|Calm");
                    Choice("\uEC4A","Speed","look.speed","relaxed|normal|snappy","Relaxed|Normal|Snappy");
                    Toggle("\uE8D2","Scroll long titles","look.marquee");
                    Toggle("\uE8B9","Color from the album cover","look.album_colour");
                }
                PrefSection("Wallpaper");
                PrefRow("\uE91B","Wallpaper gallery","Choose a still background.",null,()=>Send("wallpapers"));
                PrefRow("\uE714","Live wallpapers","Choose a video and control playback through Lively Wallpaper.",null,()=>GoPrefs("Live wallpapers"));
                break;
            case "Home panel":
                PrefSection("What the center pill opens");
                Toggle("\uE768","Music","home.media");
                Toggle("\uE916","Timer and focus","home.timer");
                Toggle("\uE8BD","Stash","home.stash","Keep recently copied items within reach.");
                Toggle("\uE73A","To do","home.todo");
                Toggle("\uEA8F","Notifications","home.notifications","Open TaskFlex with Win + N or a touchpad gesture assigned to Notification Center.");
                Toggle("\uE787","Calendar","home.calendar");
                PrefSection("Focus");
                Choice("\uE916","Session length","home.focus_minutes","15|25|45|60|90","15 min|25 min|45 min|60 min|90 min");
                break;
            case "Start menu":
                Choice("\uE80F","App view","search.list","false|true","Grid|List");
                Choice("\uE7F4","Orientation","search.tall","false|true","Wide|Tall");
                Choice("\uE8A9","Open from","search.position","0|1|2|3","Center pill|Start button|Middle|Side");
                Toggle("\uE8B7","Show widget shortcuts","search.widgets","Display pinned widgets below your apps.");
                Toggle("\uE823","Show recent files","search.recent");
                Toggle("\uE71D","Show all apps","search.all_apps");
                PrefRow("\uE8E5","Preview Start menu","",null,()=>Send("preview"));
                PrefSection("Search");
                Toggle("\uE721","Quick search with Alt + Space","general.find_key");
                Choice("\uE774","Search engine","search.engine","google|duck-duck-go|bing|brave","Google|DuckDuckGo|Bing|Brave");
                Toggle("\uE8A5","Find files","search.files","Use the Windows search index.");
                break;
            case "Startup and alerts":
                PrefRow("\uE7E8","Start with Windows","",PrefToggle("Start with Windows",(bool)state["autostart"],v=>Send("autostart","",v)));
                Toggle("\uE708","Do not disturb","alerts.do_not_disturb","New alerts wait in the Home panel.");
                Toggle("\uEA8F","Show alerts in the pill","alerts.in_pill");
                Toggle("\uE7ED","Hide duplicate Windows banners","alerts.hide_windows_banners","Hide matching pop-ups when TaskFlex handles them. Keep notification history.");
                PrefRow("\uEA8F","Open notifications","View the TaskFlex notification panel.",null,()=>Send("openNotifications"));
                Choice("\uE823","Duration","alerts.seconds","4|6|10|20","4 seconds|6 seconds|10 seconds|20 seconds");
                Toggle("\uE8D7","Offer login codes","alerts.codes");
                Toggle("\uE722","Show screenshots in the pill","alerts.shots");
                Choice("\uE756","T3 Code agents","alerts.agents","off|needed|all","Off|When needed|Also when done");
                Toggle("\uE916","Pause media before meetings","bar.meeting_pause","Pause one minute before a timed calendar event.");
                Toggle("\uE9D9","Codex usage alerts","bar.usage_alerts","Notify me at 10% remaining.");
                foreach(string name in Items("cfg.alerts.muted"))PrefRow("\uEA8F",name,"Unmute this app",null,()=>Send("unmute",name));
                PrefRow("\uEA18","Notification access","",null,()=>Send("permission"));
                PrefRow("\uE713","Windows notifications","",null,()=>Send("notifications"));
                break;
            case "Shortcuts":
                if((bool)state["trial"])Note("Test mode leaves Windows shortcuts alone. Launch TaskFlex normally to use these shortcuts.");
                Toggle("\uE765","Windows key","general.win_key","Start, Win + 1–9 or 0, Win + A, Win + B and Win + S");
                PrefRow("\uE7C9","Touchpad gestures","Assign a three- or four-finger gesture to Win + N for TaskFlex notifications.",null,()=>Send("touchpad"));
                Toggle("\uE7C4","Alt + Tab","general.alt_tab","Open the live window switcher.");
                Toggle("\uE721","Alt + Space","general.find_key","Quick search");
                Toggle("\uE767","Volume keys","general.media_keys","Show the volume in the pill.");
                Toggle("\uE8BD","Win + V","general.clips_key","Show clipboard history when enabled in Privacy.");
                PrefSection("Shortcut reference");
                foreach(string pair in new[]{"Win|Start and search","Win + 1–9 or 0|Open or switch apps","Win + Shift + 1–9 or 0|New window","Win + T|Browse taskbar apps","Win + W|Home and widgets","Win + X|Taskbar menu","Win + A|Quick settings","Win + N|Notifications","Win + B|Background apps","Win + Ctrl + V|Sound","Ctrl + Enter|Open a result as administrator","Esc|Close"}){
                    string[] p=pair.Split('|');PrefRow("\uE765",p[1],"",PrefText(p[0],13,true));
                }break;
            case "Weather and feeds":
                PrefSection("Weather");
                if(Read("cfg.weather.town")!=null)PrefRow("\uE707",Get("weather.town.name"),Get("weather.town.region"),Command("\uE711","Remove town",()=>Send("clearTown")));
                else{
                    Edit("\uE721","Town","",s=>Send("towns","",s),"Search for a town using Open-Meteo.");
                    int ix=0;
                    foreach(Obj town in Items("towns")){var n=ix++.ToString();PrefRow("\uE707",(string)town["name"],(string)town["region"],null,()=>Send("town",n));}
                }
                Choice("\uE706","Units","weather.units","celsius|fahrenheit","Celsius|Fahrenheit");
                PrefSection("Calendars");
                int pos=0;
                foreach(string domain in Items("cfg.feeds.calendars")){string n=pos++.ToString();PrefRow("\uE787",domain,"",Command("\uE711","Remove calendar",()=>Send("removeCalendar",n)));}
                Edit("\uE787","Add a calendar","",s=>Send("addCalendar","",s),"Private HTTPS .ics address from Google, Outlook or Apple");
                PrefSection("Developer");
                Edit("\uE943","GitHub",Get("feeds.github"),s=>Send("set","feeds.github",s.TrimEnd('/').Split('/').Last().TrimStart('@')),"Public contributions for this username");
                break;
            case "Privacy":
                Toggle("\uE8BD","Remember what I copy","feeds.clipboard","Use the clipboard history in Home and with Win + V.");
                PrefRow("\uE8B7","Your data","Open the separate TaskFlex folder.",null,()=>Send("folder"));
                Note("AI token usage reads counters from local Codex, Claude Code and Pi session logs when pinned or open. Connected widgets contact the providers you configure.");
                Note("Notes, screen time and clipboard history stay on this device. Unpinned login codes are forgotten on exit.");
                break;
            case "About TaskFlex":
                AboutUpdates();
                PrefSection("Help and information");
                PrefRow("\uE777","What’s new","View changes in this release.",null,()=>Send("changes"));
                PrefRow("\uE8F2","Welcome to TaskFlex","Replay the guide and choose widgets",null,()=>Send("guide"));
                if(Object.Equals(Read("legacyLayout"),true)){
                    PrefRow("\uE8B5","Restore previous layout","Import the taskbar, pins, appearance and Start settings from 1.0.1.",null,()=>{
                        if(MessageBox.Show(prefs,"Replace your current layout and appearance with the previous settings? A backup will be saved in your TaskFlex data folder.","Restore previous layout",MessageBoxButton.YesNo,MessageBoxImage.Question,MessageBoxResult.No)==MessageBoxResult.Yes)
                            Send("importLayout");
                    });
                }
                AboutCredits();

                PrefRow("\uE7E8","Quit TaskFlex","",null,()=>Send("quit"));
                break;
            case "Layout":LayoutPage();break;
            case "Pinned apps":PinsPage();break;
            case "Accounts":AccountsPage();break;
        }
    }
}
