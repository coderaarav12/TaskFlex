using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shell;
using System.Windows.Threading;

partial class TaskFlex {
    Window prefs;
    TextBox prefSearch;
    ScrollViewer prefScroll;
    StackPanel prefNav, prefBody;

    string prefPage;
    readonly Stack<string> backPages=new Stack<string>();
    static readonly string[] prefPages={"Taskbar","Appearance","Widget library","Layout","Pinned apps","Start menu","Accounts","Startup and alerts","About TaskFlex","Home panel","Shortcuts","Weather and feeds","Privacy","General","Live wallpapers"};
    static readonly string[] prefGlyphs={"\uE7F4","\uE790","\uE8B7","\uE8A9","\uE718","\uE80F","\uE77B","\uEA8F","\uE946","\uE80F","\uE765","\uE706","\uEA18","\uE713","\uE714"};
    static readonly string[] prefHints={
        "collapse apps running pins shortcuts alt tab placement docked floating size position bottom top hide Windows auto-hide behind previews hover icons",
        "color accent style theme dark light transparency finish glass glossy highlights solid transparent opacity wallpaper gallery motion speed",
        "add remove widgets gallery catalog hardware GPU CPU temperature memory fan",
        "arrange order alignment left right centered stack unstack split tiles dock matte spacing rotate",
        "pin shortcuts applications","search view orientation grid list wide tall",
        "AI token usage ChatGPT limits sign in profiles accounts","open startup login notifications meeting alerts quit exit",
        "automatic updates check for updates download install and restart version about changelog license licensing licence copyright contributors terms third party notices",
        "music focus timer tasks to-do calendar stash","keyboard hotkeys windows keys alt tab","town github calendars degrees celsius fahrenheit","clipboard data history","name language week clock system",
        "video mp4 webm mov mkv playback screen monitor lively animated background dynamic pause resume glass"
    };
    Brush PrefBase{get{return ColorOf(light?"#F3F3F3":"#202123");}}
    Brush PrefCard{get{return ColorOf(light?"#FDFDFD":"#292A2D");}}
    Brush PrefStroke{get{return ColorOf(light?"#15000000":"#50000000");}}
    Brush PrefMuted{get{return ColorOf(light?"#525459":"#C2C3C6");}}
    Brush PrefHover{get{return ColorOf(light?"#0E000000":"#10FFFFFF");}}
    Brush PrefAccent{get{return ColorOf(light?"#0067C0":"#68CCF6");}}
    TextBlock PrefText(string text,double size=14,bool strong=false,bool secondary=false){
        var t=Label(text,size,secondary?PrefMuted:ink);
        t.FontFamily=new FontFamily("Segoe UI Variable Text, Segoe UI");
        t.FontWeight=strong?FontWeights.SemiBold:FontWeights.Normal;
        t.TextTrimming=TextTrimming.CharacterEllipsis;
        t.HorizontalAlignment=HorizontalAlignment.Left;return t;
    }
    Border PrefButton(UIElement child,string name,Action action){
        var b=new Border{Child=child,Background=Brushes.Transparent,CornerRadius=new CornerRadius(5),Cursor=Cursors.Hand,SnapsToDevicePixels=true};
        EnableKey(b,name,action);
        ButtonFeedback(b);
        b.GotKeyboardFocus+=delegate{b.Effect=new System.Windows.Media.Effects.DropShadowEffect{Color=((SolidColorBrush)PrefAccent).Color,ShadowDepth=0,BlurRadius=4};};
        b.LostKeyboardFocus+=delegate{b.Effect=null;};
        b.MouseLeftButtonUp+=(s,e)=>{e.Handled=true;action();};
        return b;
    }
    FrameworkElement PrefToggle(string name,bool on,Action<bool> change){
        var toggle=new ToggleButton{IsChecked=on,Height=32,MinWidth=83,Cursor=Cursors.Hand,Background=Brushes.Transparent,Foreground=ink};
        AutomationProperties.SetName(toggle,name);
        var presenter=new FrameworkElementFactory(typeof(ContentPresenter));
        presenter.SetValue(FrameworkElement.VerticalAlignmentProperty,VerticalAlignment.Center);
        toggle.Template=new ControlTemplate(typeof(ToggleButton)){VisualTree=presenter};
        var wrap=new DockPanel{Background=Brushes.Transparent,Height=30};
        var state=PrefText("",13);state.Width=38;state.TextAlignment=TextAlignment.Right;state.Margin=new Thickness(0,0,10,0);
        var dot=new Border{Width=12,Height=12,CornerRadius=new CornerRadius(6),Margin=new Thickness(3,0,3,0)};
        var transform=new TransformGroup();
        var zoom=new ScaleTransform();var shift=new TranslateTransform(on?20:0,0);
        transform.Children.Add(zoom);transform.Children.Add(shift);
        dot.HorizontalAlignment=HorizontalAlignment.Left;
        dot.RenderTransformOrigin=new Point(.5,.5);dot.RenderTransform=transform;
        var trackSwitch=new Border{Width=40,Height=20,CornerRadius=new CornerRadius(10),BorderThickness=new Thickness(1),Child=dot};
        wrap.Children.Add(state);wrap.Children.Add(trackSwitch);toggle.Content=wrap;
        var fill=new SolidColorBrush();var stroke=new SolidColorBrush();var thumb=new SolidColorBrush();
        trackSwitch.Background=fill;trackSwitch.BorderBrush=stroke;dot.Background=thumb;
        Action paint=()=>{
            bool enabled=toggle.IsChecked==true;
            state.Text=enabled?"On":"Off";
            Brush dotTarget=enabled?(light?Brushes.White:Brushes.Black):ink;
            Brush trackTarget=enabled?PrefAccent:ColorOf(light?"#08000000":"#0CFFFFFF");
            Brush borderTarget=enabled?PrefAccent:ColorOf(light?"#737373":"#A2A2A2");
            if(toggle.IsLoaded){
                MorphColor(thumb,dotTarget);MorphColor(fill,trackTarget);MorphColor(stroke,borderTarget);
            }else{
                thumb.Color=((SolidColorBrush)dotTarget).Color;
                fill.Color=((SolidColorBrush)trackTarget).Color;
                stroke.Color=((SolidColorBrush)borderTarget).Color;
            }
            Glide(shift,TranslateTransform.XProperty,enabled?20:0);
        };
        paint();
        toggle.PreviewMouseLeftButtonDown+=delegate{
            Glide(zoom,ScaleTransform.ScaleXProperty,1.42,80);
            Glide(zoom,ScaleTransform.ScaleYProperty,.93,80);
        };
        toggle.PreviewMouseLeftButtonUp+=delegate{Grow(zoom,1.1);};
        toggle.MouseEnter+=delegate{Grow(zoom,1.16);};
        toggle.MouseLeave+=delegate{Grow(zoom,1);};
        RoutedEventHandler update=delegate{paint();change(toggle.IsChecked==true);};
        toggle.Checked+=update;toggle.Unchecked+=update;
        return toggle;
    }
    TextBlock PrefIcon(string glyph,double size=18){
        var t=Label(glyph,size,ink,true);t.FontFamily=new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets");return t;
    }
    void SettingsPanel(){GoPrefs("Taskbar");}
    void Picker(){GoPrefs("Widget library");}
    void Editor(){GoPrefs("Layout");}
    void GoPrefs(string name){NavigatePrefs(name,true);}
    void NavigatePrefs(string name,bool remember){

        bool opening=prefs==null;
        if(opening){backPages.Clear();prefPage=null;BuildPrefs();}
        if(remember&&prefPage!=null&&prefPage!=name)backPages.Push(prefPage);
        if(prefPage!=name){
            if(name=="Accounts"||prefPage=="Accounts")Send("accounts","",name=="Accounts");
            if(name!="Accounts")connection="";
        }
        int before=Array.FindIndex(navOrder,i=>prefPages[i]==prefPage);
        prefPage=name;
        prefSearch.Clear();
        RenderPrefs();
        if(opening)prefs.Show();
        FlowToPage(before,Array.FindIndex(navOrder,i=>prefPages[i]==prefPage));
        if(opening)RaisePreferences();
    }
    void BackPrefs(){
        if(prefPage=="Accounts"&&connection!=""){connection="";Redraw();return;}
        if(prefSearch.Text!=""){prefSearch.Clear();return;}
        if(backPages.Count>0)NavigatePrefs(backPages.Pop(),false);
        else if(prefPage!="Taskbar")NavigatePrefs("Taskbar",false);
    }
    void BuildPrefs(){
        var work=SystemParameters.WorkArea;
        var win=new Window{
            WindowStyle=WindowStyle.SingleBorderWindow,Title="TaskFlex Settings",
            ResizeMode=ResizeMode.CanResize,ShowActivated=!checking,ShowInTaskbar=!checking,
            Width=Math.Min(1030,work.Width-40),Height=Math.Min(748,work.Height-46),
            MinWidth=Math.Min(720,work.Width-40),MinHeight=Math.Min(480,work.Height-46),
            Background=PrefBase,UseLayoutRounding=true,SnapsToDevicePixels=true,
            FontFamily=new FontFamily("Segoe UI Variable Text, Segoe UI")
        };
        prefs=win;
        win.Left=work.Left+(work.Width-win.Width)*.5;win.Top=work.Top+(work.Height-win.Height)*.5;
        var chrome=new WindowChrome{CaptionHeight=43,GlassFrameThickness=new Thickness(0),CornerRadius=new CornerRadius(0),ResizeBorderThickness=new Thickness(6),UseAeroCaptionButtons=false};
        WindowChrome.SetWindowChrome(win,chrome);
        var rootGrid=new Grid();
        rootGrid.RowDefinitions.Add(new RowDefinition{Height=new GridLength(52)});
        rootGrid.RowDefinitions.Add(new RowDefinition());
        var side=new ColumnDefinition{Width=new GridLength(250)};rootGrid.ColumnDefinitions.Add(side);rootGrid.ColumnDefinitions.Add(new ColumnDefinition());
        win.Content=rootGrid;
        win.SourceInitialized+=delegate{
            int dark=light?0:1;
            DwmSetWindowAttribute(new System.Windows.Interop.WindowInteropHelper(win).Handle,20,ref dark,4);
        };
        var header=new DockPanel{Margin=new Thickness(9,0,0,4)};
        var back=PrefButton(PrefIcon("\uE72B",14),"Back",BackPrefs);back.Width=36;back.Height=32;
        WindowChrome.SetIsHitTestVisibleInChrome(back,true);header.Children.Add(back);
        using(var logo=typeof(TaskFlex).Assembly.GetManifestResourceStream("TaskFlex.ico")){
            win.Icon=new System.Windows.Media.Imaging.IconBitmapDecoder(logo,System.Windows.Media.Imaging.BitmapCreateOptions.None,System.Windows.Media.Imaging.BitmapCacheOption.OnLoad).Frames.OrderByDescending(x=>x.PixelWidth).First();
        }
        header.Children.Add(new Image{Source=win.Icon,Width=20,Height=20,Margin=new Thickness(6,0,10,0)});
        header.Children.Add(PrefText("TaskFlex Settings",13));rootGrid.Children.Add(header);
        var tools=new DockPanel();Grid.SetColumn(tools,1);rootGrid.Children.Add(tools);
        var captions=new StackPanel{Orientation=Orientation.Horizontal,VerticalAlignment=VerticalAlignment.Top};
        DockPanel.SetDock(captions,Dock.Right);tools.Children.Add(captions);
        var maximizeIcon=PrefIcon("\uE922",10);
        Action<TextBlock,string,Action> caption=(icon,name,click)=>{
            var b=PrefButton(icon,name,click);b.Width=46;b.Height=34;b.CornerRadius=new CornerRadius(0);
            WindowChrome.SetIsHitTestVisibleInChrome(b,true);
            if(name=="Close"){
                b.MouseEnter+=delegate{b.Background=ColorOf("#C42B1C");icon.Foreground=Brushes.White;};
                b.MouseLeave+=delegate{icon.Foreground=ink;};
            }
            captions.Children.Add(b);
        };
        caption(PrefIcon("\uE921",10),"Minimize",()=>SystemCommands.MinimizeWindow(win));
        caption(maximizeIcon,"Maximize or restore",()=>{if(win.WindowState==WindowState.Maximized)SystemCommands.RestoreWindow(win);else SystemCommands.MaximizeWindow(win);});
        caption(PrefIcon("\uE8BB",11),"Close",win.Close);
        var searchRow=new DockPanel();
        var searchIcon=PrefIcon("\uE721",14);searchIcon.Margin=new Thickness(12,0,10,0);searchRow.Children.Add(searchIcon);
        var input=new TextBox{Background=Brushes.Transparent,BorderThickness=new Thickness(0),VerticalContentAlignment=VerticalAlignment.Center,Foreground=ink,CaretBrush=ink,FontSize=14,Padding=new Thickness(0,0,6,1)};
        var reset=PrefButton(PrefIcon("\uE711",10),"Clear search",input.Clear);reset.Width=32;DockPanel.SetDock(reset,Dock.Right);searchRow.Children.Add(reset);
        var hint=PrefText("",14,false,true);hint.IsHitTestVisible=false;
        var overlay=new Grid();overlay.Children.Add(input);overlay.Children.Add(hint);searchRow.Children.Add(overlay);
        var searchBox=new Border{Height=33,CornerRadius=new CornerRadius(6),Background=ColorOf(light?"#FFFFFF":"#1C1D1F"),BorderThickness=new Thickness(1,1,1,2),BorderBrush=PrefStroke,Child=searchRow,MaxWidth=530,Margin=new Thickness(10,0,12,1)};
        WindowChrome.SetIsHitTestVisibleInChrome(searchBox,true);tools.Children.Add(searchBox);
        prefSearch=input;AutomationProperties.SetName(input,"Find a setting or widget");
        Action searchState=()=>{
            bool empty=input.Text.Length==0;
            hint.Visibility=empty?Visibility.Visible:Visibility.Hidden;reset.Visibility=empty?Visibility.Collapsed:Visibility.Visible;
            hint.Text=prefPage=="Widget library"?"Search widgets":"Find a setting";
            searchBox.BorderBrush=new LinearGradientBrush{StartPoint=new Point(0,0),EndPoint=new Point(0,1),GradientStops=new GradientStopCollection{
                new GradientStop(ColorOf(light?"#20000000":"#14FFFFFF").Color,.93),
                new GradientStop(((SolidColorBrush)(input.IsKeyboardFocused?PrefAccent:PrefMuted)).Color,.94)}};
            back.IsEnabled=backPages.Count>0||prefPage!="Taskbar"||!empty;back.Opacity=back.IsEnabled?1:.35;
        };
        input.GotKeyboardFocus+=delegate{searchState();};input.LostKeyboardFocus+=delegate{searchState();};
        input.TextChanged+=delegate{if(prefs==win)RenderPrefs();};
        prefSearchState=searchState;
        prefTheme=()=>{
            win.Background=PrefBase;UseSlimScroll(prefScroll);
            int dark=light?0:1;
            DwmSetWindowAttribute(new System.Windows.Interop.WindowInteropHelper(win).Handle,20,ref dark,4);
            foreach(var t in header.Children.OfType<TextBlock>())t.Foreground=ink;
            foreach(var b in captions.Children.OfType<Border>())((TextBlock)b.Child).Foreground=ink;
            ((TextBlock)back.Child).Foreground=ink;
            ((TextBlock)reset.Child).Foreground=ink;
            input.Foreground=ink;input.CaretBrush=ink;searchIcon.Foreground=ink;hint.Foreground=PrefMuted;
            searchBox.Background=ColorOf(light?"#FFFFFF":"#1C1D1F");
            searchState();
        };
        var nav=new StackPanel{Margin=new Thickness(12,8,4,8)};prefNav=nav;
        var navScroll=new ScrollViewer{Content=nav,VerticalScrollBarVisibility=ScrollBarVisibility.Auto,HorizontalScrollBarVisibility=ScrollBarVisibility.Disabled};
        UseSlimScroll(navScroll);
        Grid.SetRow(navScroll,1);rootGrid.Children.Add(navScroll);
        prefBody=new StackPanel{Margin=new Thickness(24,7,26,26)};
        prefScroll=new ScrollViewer{Content=prefBody,HorizontalScrollBarVisibility=ScrollBarVisibility.Disabled,VerticalScrollBarVisibility=ScrollBarVisibility.Hidden,Focusable=false};
        Grid.SetColumn(prefScroll,1);Grid.SetRow(prefScroll,1);rootGrid.Children.Add(prefScroll);
        var viewer=prefScroll;
        UseSlimScroll(viewer);
        viewer.VerticalScrollBarVisibility=ScrollBarVisibility.Auto;
        viewer.ScrollChanged+=delegate{
            double margin=viewer.ComputedVerticalScrollBarVisibility==Visibility.Visible?10:26;
            if(prefBody!=null&&viewer==prefScroll&&prefBody.Margin.Right!=margin)
                prefBody.Margin=new Thickness(24,7,margin,26);
        };
        win.PreviewKeyDown+=(s,e)=>{
            if(e.Key==Key.Escape){if(input.Text!="")input.Clear();else win.Close();e.Handled=true;}
            if(e.Key==Key.PageDown||e.Key==Key.PageUp){if(e.Key==Key.PageDown)viewer.PageDown();else viewer.PageUp();e.Handled=true;}
            if(e.Key==Key.F&&Keyboard.Modifiers==ModifierKeys.Control){input.Focus();input.SelectAll();e.Handled=true;}
            if(e.SystemKey==Key.Left&&Keyboard.Modifiers==ModifierKeys.Alt){BackPrefs();e.Handled=true;}
        };
        win.SizeChanged+=delegate{side.Width=new GridLength(win.ActualWidth<870?205:250);};
        win.StateChanged+=delegate{
            bool maximized=win.WindowState==WindowState.Maximized;
            rootGrid.Margin=maximized?SystemParameters.WindowResizeBorderThickness:new Thickness(0);
            maximizeIcon.Text=maximized?"\uE923":"\uE922";
        };
        win.Closed+=delegate{
            Application.Current.Shutdown();
            if(prefs!=win)return;
            prefs=null;prefNav=null;prefScroll=null;prefSearch=null;prefSearchState=null;prefTheme=null;prefBody=null;backPages.Clear();
        };
    }
    Action prefSearchState,prefTheme;
    static readonly int[] navOrder={0,1,14,2,3,4,5,9,6,7,10,11,12,13,8};
    void RenderPrefs(){
        prefSearchState();
        prefNav.Children.Clear();prefBody.Children.Clear();
        foreach(int i in navOrder){
            string title=prefPages[i];bool selected=prefPage==title;
            var line=new DockPanel();
            line.Children.Add(new Border{Width=3,Height=17,Background=selected?PrefAccent:Brushes.Transparent,CornerRadius=new CornerRadius(2)});
            var icon=new Viewbox{Child=PageSymbol(i),Width=21,Height=21,Margin=new Thickness(11,0,14,0)};
            line.Children.Add(icon);line.Children.Add(PrefText(title));
            var b=PrefButton(line,title,()=>GoPrefs(title));b.Height=39;b.Margin=new Thickness(0,1.5,0,1.5);
            if(selected)b.Background=ColorOf(light?"#10000000":"#10FFFFFF");
            prefNav.Children.Add(b);
        }
        string query=prefSearch.Text.Trim();
        bool filter=query.Length>0&&prefPage!="Widget library";
        var heading=PrefText(filter?"Search results":prefPage,28,true);heading.Margin=new Thickness(0,0,0,21);
        prefBody.Children.Add(heading);
        if(filter){
            bool found=false;
            for(int i=0;i<prefPages.Length;i++){
                string name=prefPages[i];
                if((name+" "+prefHints[i]).IndexOf(query,StringComparison.OrdinalIgnoreCase)<0)continue;
                found=true;PrefRow(prefGlyphs[i],name,"",null,()=>GoPrefs(name));
            }
            if(catalog.Any(k=>k.IndexOf(query,StringComparison.OrdinalIgnoreCase)>=0)||Items("builtins").Cast<Dictionary<string,object>>().Any(k=>((string)k["label"]).IndexOf(query,StringComparison.OrdinalIgnoreCase)>=0)){
                found=true;PrefRow("\uE8B7","Search the widget library",query,null,()=>{GoPrefs("Widget library");prefSearch.Text=query;});
            }

            if(!found)prefBody.Children.Add(PrefText("No settings or widgets found.",14,false,true));
        }else if(prefPage=="Widget library")LibraryPage(prefBody,query);
        else ShowPrefPage();
        prefScroll.ScrollToTop();
    }
}
