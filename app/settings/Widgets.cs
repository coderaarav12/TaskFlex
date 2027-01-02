using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Automation;
using Obj=System.Collections.Generic.Dictionary<string,object>;

partial class TaskFlex {
    TextBlock statusLine;
    string stackTarget;
    static string Source(string key){
        if(key=="Dodo Chart")return "Dodo Payments";
        if(key.EndsWith(" Chart")&&key!="Stock Chart"&&key!="DataFast Chart")return key.Substring(0,key.Length-6);
        return key;
    }
    static StackPanel Buttons(){return new StackPanel{Orientation=Orientation.Horizontal};}
    void Builtin(Obj item){
        string key=(string)item["key"],label=(string)item["label"];
        PrefRow(key=="tokens"?"\uE9D9":"\uE8A9",label,key=="tokens"?"Local Codex, Claude Code and Pi usage.":"Taskbar items",PrefToggle(label,(bool)item["on"],v=>Send("builtin",key,v)));
    }
    void LibraryPage(StackPanel body,string query){
        var filters=new[]{"All widgets","Pinned","Taskbar items"}.Concat(categories.Distinct()).ToArray();
        var panel=new DockPanel{Margin=new Thickness(0,0,0,12)};
        var choose=PrefChoice("Filter widgets",filters,selectedGroup,v=>{selectedGroup=v;Redraw();});
        panel.Children.Add(choose);
        var arrange=PrefText("Arrange widgets");arrange.Foreground=PrefAccent;
        var jump=PrefButton(arrange,"Arrange widgets",Editor);jump.HorizontalAlignment=HorizontalAlignment.Right;jump.Padding=new Thickness(8,4,8,4);
        panel.Children.Add(jump);body.Children.Add(panel);
        var pins=Items("order").Cast<Obj>().SelectMany(it=>AsList(it["members"])).Select(Convert.ToInt32).ToArray();
        int count=0;
        foreach(Obj item in Items("builtins")){
            bool tokens=(string)item["key"]=="tokens";
            bool matches=query.Length>0?((string)item["label"]).IndexOf(query,StringComparison.OrdinalIgnoreCase)>=0:
                selectedGroup=="Pinned"?(bool)item["on"]:selectedGroup=="Taskbar items"||tokens&&(selectedGroup=="All widgets"||selectedGroup=="AI");
            if(matches){Builtin(item);count++;}
        }
        for(int n=0;n<catalog.Length;n++){
            string key=catalog[n],cat=categories[n],source=Source(key);
            bool on=pins.Contains(n);
            if(key=="Apps")continue;

            if(query.Length==0&&selectedGroup!="All widgets"&&(selectedGroup=="Pinned"?!on:cat!=selectedGroup))continue;
            if(query.Length>0&&!((key+" "+cat).Split(' ').Any(w=>w.StartsWith(query,StringComparison.OrdinalIgnoreCase))||key.IndexOf(query,StringComparison.OrdinalIgnoreCase)>=0&&query.Length>2))continue;
            var row=Buttons();
            if(key=="Calendar")row.Children.Add(Command("\uE71B","Configure calendar",()=>GoPrefs("Weather and feeds")));
            if(fields.ContainsKey(source))row.Children.Add(Command("\uE71B","Configure "+key,()=>OpenConnection(source)));
            row.Children.Add(PrefToggle(key,on,v=>Send("widget",key,v)));
            row.Children.Add(Command("\uE76C","Open "+key,()=>Send("show",key)));
            string line=StringValue("readings."+source);
            string glyph=cat=="AI"?"\uE9D9":cat=="Clocks"?"\uE823":cat=="Weather"?"\uE706":cat=="Productivity"?"\uE73A":cat=="System"?"\uE950":"\uE8A9";
            switch(key){
                case "Tray":glyph="\uE70E";break;
                case "RAM":case "Top RAM":glyph="\uEEA0";break;
                case "Top CPU":glyph="\uE9D9";break;
                case "Language":glyph="\uE774";break;
                case "Network":glyph="\uE701";break;
                case "GPU":case "GPU Memory":glyph="\uE7F4";break;
                case "GPU Power":glyph="\uE945";break;
                case "Fan Speed":glyph="\uEC4A";break;
                case "Temperature":case "CPU Temperature":case "GPU Temperature":glyph="\uE9CA";break;
                case "Timer":case "Stopwatch":glyph="\uE916";break;
                case "Pomodoro":glyph="\uF272";break;
                case "Keyboard":glyph="\uE765";break;
                case "Quick Toggles":glyph="\uE713";break;
                case "Theme Toggle":glyph="\uE790";break;
                case "Brightness":glyph="\uE706";break;
                case "Notifications":glyph="\uEA8F";break;
                case "Do Not Disturb":glyph="\uE708";break;
                case "Calendar":glyph="\uE787";break;
                case "Notes":glyph="\uE70F";break;
                case "Audio Output":glyph="\uE767";break;
                case "Microphone":glyph="\uE720";break;
                case "Gmail":glyph="\uE715";break;
                case "Search":glyph="\uE721";break;
                case "Show Desktop":glyph="\uE7F4";break;
                case "Screenshot Capture":glyph="\uE722";break;
                case "Recycle Bin":glyph="\uE74D";break;
                case "Apps":glyph="\uE8A9";break;
                default:if(key.StartsWith("Battery"))glyph="\uEBA7";else if(key.StartsWith("Now Playing"))glyph="\uE768";break;
            }
            PrefRow(glyph,key=="Temperature"?"System temperature":key,cat+(line.Length==0?"":"   ·   "+line),row);count++;
        }
        if(count==0)Note("No widgets match your search.");
    }
    void LayoutPage(){
        Choice("\uE8A9","Layout style","bar.layout","dock|split|tiles|stack|matte","Dock|Split|Tiles|Stack|Matte","Split places widgets on either side. Tiles spreads them across the display.");
        if(Get("bar.layout")!="split"&&Get("bar.layout")!="tiles")Choice("\uE8E4","Alignment","bar.alignment","1|0|2","Left|Center|Right");
        Choice("\uE8A9","Spacing","bar.spacing","1|0|2","Compact|Normal|Wide");
        PrefRow("\uE8B7","Widget library","Add or remove widgets.",null,Picker);
        PrefSection("Widget stacks");
        var items=Items("order").Cast<Obj>().ToArray();
        var groups=items.Select(it=>AsList(it["memberNames"]).Cast<string>().ToArray()).Where(g=>g.Length>0).ToArray();
        if(!groups.Any(g=>g[0]==stackTarget))stackTarget=null;
        Toggle("\uE895","Rotate stacked widgets","bar.rotate","Hover to pause. Scroll over a stack to switch widgets.");
        if(groups.Length<2)Note("Add at least two widgets to the taskbar to create a stack.");
        else Note(stackTarget==null?"Drop one widget onto another on the taskbar, or choose Stack below.":"Choose Add to join a widget to "+stackTarget+".");
        foreach(var group in groups.Where(g=>g.Length>1)){
            string first=group[0];
            var separate=PrefButton(PrefText("Separate",13),"Separate "+first+" stack",()=>{stackTarget=null;Send("separate",first);});
            separate.Padding=new Thickness(10,6,10,6);
            PrefRow("\uE8A9",first+" stack",String.Join("  ·  ",group),separate);
        }
        PrefSection("Arrange the bar");
        for(int index=0;index<items.Length;index++){
            int n=index;string id=n.ToString();
            var item=items[n];var commands=Buttons();
            var members=AsList(item["memberNames"]).Cast<string>().ToArray();
            string name=(string)item["name"];
            if(members.Length>0&&groups.Length>=2){
                var key=members[0];
                string verb=stackTarget==null?"Stack":stackTarget==key?"Cancel":"Add";
                var stack=PrefButton(PrefText(verb,13),verb+" "+name,()=>{
                    if(stackTarget==null){stackTarget=key;Redraw();}
                    else{var target=stackTarget;stackTarget=null;if(key!=target)Send("stack",key,target);else Redraw();}
                });
                stack.Padding=new Thickness(10,6,10,6);
                commands.Children.Add(stack);
            }
            if(n>0)commands.Children.Add(Command("\uE74A","Move "+name+" up",()=>Send("move",id,n-1)));
            if(n<items.Length-1)commands.Children.Add(Command("\uE74B","Move "+name+" down",()=>Send("move",id,n+1)));
            var row=PrefRow("\uE700",name,"",commands);
            row.AllowDrop=true;
            Point start=new Point();
            row.PreviewMouseLeftButtonDown+=(s,e)=>start=e.GetPosition(row);
            row.MouseMove+=(s,e)=>{
                if(e.LeftButton==MouseButtonState.Pressed&&(start-e.GetPosition(row)).Length>9&&row.IsMouseCaptured){
                    row.ReleaseMouseCapture();
                    DragDrop.DoDragDrop(row,new DataObject("TaskFlexOrder",id),DragDropEffects.Move);
                }
            };
            row.MouseLeftButtonDown+=(s,e)=>{if(!commands.IsMouseOver)row.CaptureMouse();};
            row.MouseLeftButtonUp+=delegate{row.ReleaseMouseCapture();};
            row.Drop+=(s,e)=>{var src=e.Data.GetData("TaskFlexOrder") as string;if(src!=null)Send("move",src,n);};
        }
        PrefSection("Taskbar items");
        foreach(Obj item in Items("builtins"))Builtin(item);
        Choice("\uEDA2","Disk reading","bar.disk","free|activity","Free space|Activity");
    }
    void PinsPage(){
        PrefRow("\uE710","Pin an app","Select an application or shortcut.",null,()=>{
            var dialog=new Microsoft.Win32.OpenFileDialog{Filter="Applications and shortcuts|*.exe;*.lnk",CheckFileExists=true};
            if(dialog.ShowDialog(prefs)==true)Send("pin","",dialog.FileName);
        });
        var list=Items("pins");
        for(int n=0;n<list.Length;n++){
            int i=n;string key=i.ToString(),name=(string)list[n];var commands=Buttons();
            if(i>0)commands.Children.Add(Command("\uE74A","Move "+name+" up",()=>Send("pinMove",key,i-1)));
            if(i+1<list.Length)commands.Children.Add(Command("\uE74B","Move "+name+" down",()=>Send("pinMove",key,i+1)));
            commands.Children.Add(Command("\uE77A","Unpin "+name,()=>Send("unpin",key)));
            PrefRow("\uE718",name,"",commands);
        }
        foreach(string key in Items("cfg.bar.hidden_apps"))PrefRow("\uE7B3",System.IO.Path.GetFileNameWithoutExtension(key),"Show this app again",null,()=>Send("unhide",key));
    }
    void OpenConnection(string k){GoPrefs("Accounts");connection=k;Redraw();}
    void LimitCards(){
        PrefSection("Codex plan limits");
        foreach(Obj profile in Items("profiles")){
            var id=(string)profile["id"];
            var email=(string)profile["email"];
            var label=(string)profile["label"];
            var card=new StackPanel{Margin=new Thickness(16,13,16,14)};
            var header=new DockPanel();
            var icon=PrefIcon("\uE77B",16);icon.Margin=new Thickness(0,0,12,0);header.Children.Add(icon);
            if(id!=""){
                var remove=Command("\uE8A7","Sign out of "+email,()=>Send("logout","ChatGPT Usage",id));
                DockPanel.SetDock(remove,Dock.Right);header.Children.Add(remove);
            }
            var title=PrefText(email,14,true);
            title.TextTrimming=TextTrimming.CharacterEllipsis;
            title.ToolTip=email;
            if(email!=label){
                var tag=PrefText(label,12,false,true);
                tag.Margin=new Thickness(10,0,6,0);DockPanel.SetDock(tag,Dock.Right);header.Children.Add(tag);
            }
            header.Children.Add(title);card.Children.Add(header);
            var windows=AsList(profile["windows"]);
            foreach(Obj period in windows){
                var left=Convert.ToDouble(period["left"]);
                var reset=(string)period["reset"];
                var row=new DockPanel{Margin=new Thickness(0,11,0,6)};
                var amount=PrefText(left.ToString("0.#")+"% left",12,true);
                amount.Foreground=left<=10?ColorOf(light?"#9A4300":"#FFBA72"):PrefAccent;
                DockPanel.SetDock(amount,Dock.Right);row.Children.Add(amount);
                var span=PrefText((string)period["period"],13,true);span.Margin=new Thickness(0,0,12,0);row.Children.Add(span);
                var detail=PrefText(reset==""?"Reset time unavailable":reset,12,false,true);
                detail.TextWrapping=TextWrapping.Wrap;row.Children.Add(detail);card.Children.Add(row);
                var track=new Grid{Height=5};
                track.Children.Add(new Border{Background=PrefHover,CornerRadius=new CornerRadius(3)});
                track.Children.Add(new Border{Background=amount.Foreground,CornerRadius=new CornerRadius(3),RenderTransform=new ScaleTransform(left/100,1)});
                AutomationProperties.SetName(track,span.Text+", "+amount.Text);
                card.Children.Add(track);
            }
            if(windows.Length==0){
                var status=PrefText((string)profile["status"],12,false,true);
                status.Margin=new Thickness(28,5,0,0);card.Children.Add(status);
            }
            prefBody.Children.Add(new Border{Background=PrefCard,BorderBrush=PrefStroke,BorderThickness=new Thickness(1),CornerRadius=new CornerRadius(8),Margin=new Thickness(0,0,0,6),Child=card});
        }
    }
    void AccountsPage(){
        if(!fields.ContainsKey(connection)){
            if(Object.Equals(Read("legacyAccounts"),true)){
                PrefRow("\uE8B5","Import previous accounts","Add missing accounts from TaskFlex 1.0.1. Keep current connections.",null,()=>Send("importAccounts"));
            }
            LimitCards();
            PrefRow("\uE77B","Manage Codex accounts","Add another account or connect a usage feed.",null,()=>OpenConnection("ChatGPT Usage"));
            Choice("\uE77B","ChatGPT on the taskbar","bar.compact_accounts","false|true","Account strip|Compact","The strip shows up to three extra profiles.");
            PrefRow("\uE9D9","AI token usage","Today and the last seven days on this PC.",null,()=>Send("tokens"));
            PrefRow("\uE72C","Refresh usage","",null,()=>Send("refresh"));
            if(StringValue("status")!="")Note(StringValue("status"));
            string section="";
            foreach(string k in fields.Keys.OrderBy(k=>categories[Array.IndexOf(catalog,k)]=="AI"?0:1)){
                string cat=categories[Array.IndexOf(catalog,k)];
                if(cat!=section){PrefSection(cat);section=cat;}
                string v=StringValue("readings."+k);
                PrefRow("\uE77B",k,v!=""?v:Items("connected").Contains(k)?"Connected":"Set up",null,()=>OpenConnection(k));
            }
            return;
        }
        var source=connection;
        PrefRow("\uE72B","All accounts","",null,()=>{connection="";Redraw();});
        PrefSection(source);
        statusLine=Note(StringValue("status"));statusLine.MinHeight=16;
        if(source=="ChatGPT Usage"){
            PrefRow("\uE710","Add Codex profile","Sign in separately without changing your default profile.",null,()=>{statusLine.Text="Waiting for sign-in…";Send("login",source,"");});
            LimitCards();
        }
        if((bool)state["google"]&&new[]{"YouTube","Gmail","Search Console"}.Contains(source))
            PrefRow("\uE77B","Sign in with Google","",null,()=>Send("login",source,""));
        if(categories[Array.IndexOf(catalog,source)]=="AI")Note("Supported local clients work without a feed. Saving a feed overrides their readings.");
        var inputs=new List<Func<string>>();
        foreach(string label in fields[source]){
            string title=label.TrimStart('*');
            if(label.StartsWith("*")){
                var box=new PasswordBox{Height=33,Width=175,Padding=new Thickness(8,0,8,0),VerticalContentAlignment=VerticalAlignment.Center,Background=PrefHover,Foreground=ink,CaretBrush=ink,BorderBrush=PrefStroke};
                AutomationProperties.SetName(box,title);
                inputs.Add(()=>box.Password);PrefRow("\uE8D7",title,"",box);
            }else{
                var t=Entry(title);inputs.Add(()=>t.Text);PrefRow("\uE8D2",title,"",t);
            }
        }
        PrefRow("\uE74E","Save connection","Saved for this Windows account.",null,()=>{Send("save",source,inputs.Select(f=>f()).ToArray());Redraw();});
        if(Items("connected").Contains(source))PrefRow("\uE74D","Disconnect","Remove saved details.",null,()=>Send("clear",source));
    }
}
