using System;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;

partial class TaskFlex {
    bool showCredits;
    Border updateAction;
    TextBlock updateStatus;

    void AboutUpdates(){
        string current=StringValue("update.current");
        if(current=="")current=typeof(TaskFlex).Assembly.GetName().Version.ToString(3);
        var card=new StackPanel();
        var headline=new DockPanel{Margin=new Thickness(18,16,16,14)};
        var logo=new Image{Source=prefs.Icon,Width=48,Height=48,Stretch=Stretch.Uniform,
            VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(0,0,14,0)};
        RenderOptions.SetBitmapScalingMode(logo,BitmapScalingMode.HighQuality);
        AutomationProperties.SetName(logo,"TaskFlex logo");
        headline.Children.Add(logo);
        var product=new StackPanel{VerticalAlignment=VerticalAlignment.Center};
        product.Children.Add(PrefText("TaskFlex",19,true));
        product.Children.Add(PrefText("Version "+current+"   ·   Windows x64",13,false,true));
        headline.Children.Add(product);
        card.Children.Add(headline);
        card.Children.Add(new Border{Height=1,Background=PrefStroke});

        string phase=StringValue("update.phase"),version=StringValue("update.version");
        bool installed=Object.Equals(Read("update.installed"),true);
        bool auto=Object.Equals(Read("cfg.general.automatic_updates"),true);
        bool busyUpdate=phase=="Checking"||phase=="Downloading"||phase=="Installing";
        string title="Software updates",status="Check for the latest stable release on GitHub.";
        string label="Check for updates",op="checkUpdate",icon="\uE895";
        switch(phase){
            case "Checking":title="Checking for updates…";status="Looking for a new release on GitHub.";label="Checking…";break;
            case "Current":
                title="You’re up to date";icon="\uE73E";
                long time=Convert.ToInt64(Read("update.checked"));
                status=time>0?"Last checked "+DateTimeOffset.FromUnixTimeSeconds(time).LocalDateTime.ToString("g"):"Latest version installed.";
                break;
            case "Available":
                title="Version "+version+" is available";status="Download the signed installer from GitHub.";
                label="Download update";op="downloadUpdate";icon="\uE896";break;
            case "Downloading":
                title="Downloading "+version+"…";status="TaskFlex verifies the installer before updating.";
                label="Downloading…";icon="\uE896";break;
            case "Ready":
                title="Version "+version+" is ready";icon="\uE73E";
                status=auto?"Close Settings to update when idle.":"Restart TaskFlex to finish updating.";
                label="Install and restart";op="applyUpdate";break;
            case "Installing":title="Restarting TaskFlex…";status="Your settings will be kept.";label="Installing…";break;
            case "Failed":title="Update unsuccessful";status=StringValue("update.error");label="Try again";icon="\uE7BA";break;
        }
        if(!installed){
            title="Software updates";
            status="Automatic updates require the installed version of TaskFlex.";
            label="View releases";op="viewReleases";
        }
        var row=new DockPanel{Margin=new Thickness(18,13,16,14)};
        var text=PrefText(label,13,true);
        text.Foreground=light?Brushes.White:Brushes.Black;
        var face=new Border{Background=PrefAccent,Padding=new Thickness(15,8,15,8),CornerRadius=new CornerRadius(5),Child=text};
        updateAction=PrefButton(face,label,()=>Send(op));
        updateAction.IsEnabled=!busyUpdate;
        updateAction.Opacity=busyUpdate?.62:1;
        updateAction.VerticalAlignment=VerticalAlignment.Center;
        updateAction.Margin=new Thickness(12,0,0,0);
        DockPanel.SetDock(updateAction,Dock.Right);
        row.Children.Add(updateAction);
        var mark=PrefIcon(icon,17);
        mark.Margin=new Thickness(0,2,13,0);
        mark.VerticalAlignment=VerticalAlignment.Top;
        mark.Foreground=phase=="Failed"?ColorOf(light?"#9D4000":"#FFBE80"):phase=="Current"||phase=="Ready"?ColorOf(light?"#107C10":"#6EDB9C"):PrefAccent;
        row.Children.Add(mark);
        var details=new StackPanel{VerticalAlignment=VerticalAlignment.Center};
        var heading=PrefText(title,14,true);
        heading.TextWrapping=TextWrapping.Wrap;
        details.Children.Add(heading);
        updateStatus=PrefText(status,12,false,true);
        updateStatus.TextWrapping=TextWrapping.Wrap;
        updateStatus.Margin=new Thickness(0,3,0,0);
        AutomationProperties.SetName(updateStatus,title+". "+status);
        details.Children.Add(updateStatus);
        row.Children.Add(details);
        card.Children.Add(row);
        prefBody.Children.Add(new Border{Child=card,CornerRadius=new CornerRadius(8),Background=PrefCard,BorderBrush=PrefStroke,BorderThickness=new Thickness(1),Margin=new Thickness(0,0,0,6)});
        var toggle=PrefToggle("Automatic updates",auto,on=>Send("set","general.automatic_updates",on));
        toggle.IsEnabled=phase!="Installing";
        PrefRow("\uE895","Automatic updates","Check GitHub at startup and every six hours. Install signed updates and restart TaskFlex when idle.",toggle);
    }
    void AboutCredits(){
        var arrow=Chevron();
        arrow.RenderTransformOrigin=new Point(.5,.5);
        arrow.RenderTransform=new RotateTransform(showCredits?-90:90);
        var row=PrefRow("\uE946","Licenses and credits","GPLv3, contributors and third-party libraries",arrow,()=>{
            showCredits=!showCredits;
            Redraw();
        });
        AutomationProperties.SetHelpText(row.Child,showCredits?"Expanded":"Collapsed");
        if(showCredits){
            Note("© 2026 TaskFlex contributors. You may use, modify and redistribute TaskFlex under GPLv3. It comes without warranty.");
            PrefRow("\uE8A5","TaskFlex license","GNU General Public License, version 3 only",null,()=>ReadNotice("LICENSE"));
            PrefRow("\uE946","Credits and modifications","Project history and component licenses",null,()=>ReadNotice("NOTICE.txt"));
            PrefRow("\uE8A5","Desktop libraries","Rust dependency licenses",null,()=>ReadNotice(@"licenses\RUST-LICENSES.txt"));
            PrefRow("\uE8A5","Widget libraries","Icons and Python dependencies",null,()=>ReadNotice(@"widgets\THIRD-PARTY-NOTICES.txt"));
            if(System.IO.File.Exists(System.IO.Path.Combine(dir,@"widgets\runtime\python.exe")))
                PrefRow("\uE8A5","Runtime licenses","Python and bundled packages",null,()=>ReadNotice(@"licenses\RUNTIME-LICENSES.txt"));
        }
    }
}
