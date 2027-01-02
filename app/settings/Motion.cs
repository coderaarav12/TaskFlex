using System;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Markup;
using System.Windows.Input;

partial class TaskFlex {
    static double speedFactor=1;
    static bool springy=true;
    static TimeSpan Timing(int ms){return TimeSpan.FromMilliseconds(ms*speedFactor);}
    // Windows reveal follows the pointer and fades independently of the selected row.
    void ButtonFeedback(Border b){
        var zoom=new ScaleTransform();
        b.RenderTransformOrigin=new Point(.5,.5);b.RenderTransform=zoom;
        var glow=new RadialGradientBrush{
            RadiusX=125,RadiusY=70,MappingMode=BrushMappingMode.Absolute,
            Opacity=0
        };
        glow.GradientStops.Add(new GradientStop(ColorOf(light?"#170070CE":"#228ED6FF").Color,0));
        glow.GradientStops.Add(new GradientStop(ColorOf(light?"#0B2C4B68":"#11FFFFFF").Color,1));
        Brush normal=null;
        Action<Point> point=p=>glow.Center=glow.GradientOrigin=p;
        Action<bool> press=down=>{
            var target=down?(b.ActualWidth>100?.987:.91):1;
            Glide(zoom,ScaleTransform.ScaleXProperty,target,down?75:185);
            Glide(zoom,ScaleTransform.ScaleYProperty,down?.94:1,down?75:185);
            Glide(glow,Brush.OpacityProperty,down?1:b.IsMouseOver?.72:0,down?72:130);
        };
        b.MouseEnter+=(s,e)=>{
            if(b.Background!=glow)normal=b.Background;
            point(e.GetPosition(b));
            b.Background=glow;
            Glide(glow,Brush.OpacityProperty,.72,125);
        };
        b.MouseMove+=(s,e)=>{if(SystemParameters.ClientAreaAnimation)point(e.GetPosition(b));};
        b.MouseLeave+=delegate{
            press(false);
            if(normal!=null){
                var previous=normal as SolidColorBrush;
                if(previous!=null&&previous.Color.A!=0||b.Background!=glow)b.Background=normal;
            }
        };
        b.PreviewMouseLeftButtonDown+=delegate{press(true);};
        b.PreviewMouseLeftButtonUp+=delegate{press(false);};
        b.PreviewKeyDown+=(s,e)=>{if(e.Key==Key.Space||e.Key==Key.Enter)press(true);};
        b.PreviewKeyUp+=(s,e)=>{if(e.Key==Key.Space||e.Key==Key.Enter)press(false);};
        b.LostKeyboardFocus+=delegate{press(false);};
    }
    static void MorphColor(SolidColorBrush brush,Brush end){
        var target=((SolidColorBrush)end).Color;
        Color from=brush.Color;
        brush.BeginAnimation(SolidColorBrush.ColorProperty,null);
        brush.Color=target;
        if(!SystemParameters.ClientAreaAnimation||target==from)return;
        brush.BeginAnimation(SolidColorBrush.ColorProperty,new ColorAnimation(from,target,Timing(145)){
            EasingFunction=new CubicEase{EasingMode=EasingMode.EaseOut},FillBehavior=FillBehavior.Stop
        });
    }
    void FlowToPage(double from,double to){
        if(!SystemParameters.ClientAreaAnimation||prefBody==null||from==to)return;
        var offset=new TranslateTransform();
        prefBody.RenderTransform=offset;
        Glide(offset,TranslateTransform.YProperty,0,220,from>to?-11:11);
        prefBody.BeginAnimation(UIElement.OpacityProperty,new DoubleAnimation(.55,1,Timing(165)){
            EasingFunction=new CubicEase{EasingMode=EasingMode.EaseOut},FillBehavior=FillBehavior.Stop
        });
        if(from<0||to<0||prefNav.Children.Count<=to)return;
        var navItem=(Border)prefNav.Children[(int)to];
        var stripe=(Border)((DockPanel)navItem.Child).Children[0];
        var slide=new TranslateTransform();
        stripe.RenderTransform=slide;
        Glide(slide,TranslateTransform.YProperty,0,245,42*(from-to));
    }
    // Commit the endpoint as the base value. Mid-flight changes start at the visible position.
    static void Glide(Animatable obj,DependencyProperty property,double end,int ms=167,double? start=null){
        double from=start??(double)obj.GetValue(property);
        obj.BeginAnimation(property,null);
        obj.SetValue(property,end);
        if(!SystemParameters.ClientAreaAnimation||Math.Abs(from-end)<.001)return;
        obj.BeginAnimation(property,new DoubleAnimation(from,end,Timing(ms)){
            EasingFunction=springy&&obj is ScaleTransform&&end==1?(IEasingFunction)new BackEase{Amplitude=.7,EasingMode=EasingMode.EaseOut}:new CubicEase{EasingMode=EasingMode.EaseOut},FillBehavior=FillBehavior.Stop
        },HandoffBehavior.SnapshotAndReplace);
    }
    static void Grow(ScaleTransform zoom,double value){
        Glide(zoom,ScaleTransform.ScaleXProperty,value,100);
        Glide(zoom,ScaleTransform.ScaleYProperty,value,100);
    }
    void AnimateChoices(ComboBox box){
        var arrow=new RotateTransform();
        box.Loaded+=delegate{
            ((FrameworkElement)box.Template.FindName("Arrow",box)).RenderTransform=arrow;
            var popup=(Popup)box.Template.FindName("PART_Popup",box);
            popup.PopupAnimation=SystemParameters.ClientAreaAnimation?PopupAnimation.Fade:PopupAnimation.None;
        };
        box.DropDownOpened+=delegate{
            Glide(arrow,RotateTransform.AngleProperty,180);
            var popup=(Popup)box.Template.FindName("PART_Popup",box);
            var sheet=popup.Child;
            var offset=sheet.RenderTransform as TranslateTransform;
            if(offset==null)sheet.RenderTransform=offset=new TranslateTransform();
            var above=sheet.IsVisible&&sheet.PointToScreen(new Point()).Y<box.PointToScreen(new Point()).Y;
            Glide(offset,TranslateTransform.YProperty,0,167,above?9:-9);
        };
        box.DropDownClosed+=delegate{Glide(arrow,RotateTransform.AngleProperty,0,130);};
    }
    bool LevelInUse(Slider slider){
        return slider.IsMouseCaptureWithin||slider.IsKeyboardFocused&&(
            Keyboard.IsKeyDown(Key.Left)||Keyboard.IsKeyDown(Key.Right)||Keyboard.IsKeyDown(Key.Up)||
            Keyboard.IsKeyDown(Key.Down)||Keyboard.IsKeyDown(Key.Home)||Keyboard.IsKeyDown(Key.End)||
            Keyboard.IsKeyDown(Key.PageUp)||Keyboard.IsKeyDown(Key.PageDown));
    }
    void CommitLevel(Slider slider,Action commit){
        slider.PreviewMouseLeftButtonUp+=delegate{if(slider.IsEnabled)commit();};
        slider.PreviewKeyUp+=(sender,args)=>{
            switch(args.Key){
                case System.Windows.Input.Key.Left:case System.Windows.Input.Key.Right:
                case System.Windows.Input.Key.Up:case System.Windows.Input.Key.Down:
                case System.Windows.Input.Key.PageUp:case System.Windows.Input.Key.PageDown:
                case System.Windows.Input.Key.Home:case System.Windows.Input.Key.End:commit();break;
            }
        };
    }
    static ControlTemplate railTemplate;
    void StyleLevel(Slider slider,string name){
        slider.Resources["ThumbAccent"]=PrefAccent;slider.Resources["ThumbShell"]=ColorOf(light?"#FFFFFF":"#47494E");
        slider.Resources["Rail"]=ColorOf(light?"#828282":"#999999");
        if(railTemplate==null)railTemplate=(ControlTemplate)XamlReader.Parse(@"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' TargetType='Slider'>
 <Grid Height='32' Background='Transparent'>
  <Border Height='4' Margin='7,0' Background='{DynamicResource Rail}' CornerRadius='2'/>
  <Track Name='PART_Track'>
   <Track.DecreaseRepeatButton><RepeatButton Command='Slider.DecreaseLarge'>
    <RepeatButton.Template><ControlTemplate TargetType='RepeatButton'>
      <Border Background='{DynamicResource ThumbAccent}' Margin='7,0,-4,0' Height='4' CornerRadius='2'/>
    </ControlTemplate></RepeatButton.Template>
   </RepeatButton></Track.DecreaseRepeatButton>
   <Track.IncreaseRepeatButton><RepeatButton Command='Slider.IncreaseLarge' Opacity='0'/></Track.IncreaseRepeatButton>
   <Track.Thumb><Thumb Width='20' Height='20'><Thumb.Template>
    <ControlTemplate TargetType='Thumb'>
     <Grid><Ellipse Fill='{DynamicResource ThumbShell}' Stroke='#31000000'/><Ellipse Name='Dot' RenderTransformOrigin='0.5,0.5' Width='12' Height='12' Fill='{DynamicResource ThumbAccent}'><Ellipse.RenderTransform><ScaleTransform/></Ellipse.RenderTransform></Ellipse></Grid>
    </ControlTemplate>
   </Thumb.Template></Thumb></Track.Thumb>
  </Track>
 </Grid>
</ControlTemplate>");

        slider.Template=railTemplate;slider.IsMoveToPointEnabled=true;
        AutomationProperties.SetName(slider,name);
        slider.Loaded+=delegate{
            var track=(Track)slider.Template.FindName("PART_Track",slider);
            var thumb=track.Thumb;thumb.ApplyTemplate();
            var dot=(FrameworkElement)thumb.Template.FindName("Dot",thumb);
            var zoom=new ScaleTransform();dot.RenderTransform=zoom;
            var slide=new TranslateTransform();
            thumb.RenderTransform=slide;
            var scale=new ScaleTransform();
            track.DecreaseRepeatButton.RenderTransform=scale;
            Action size=()=>Grow(zoom,thumb.IsDragging?.83:thumb.IsMouseOver?1.17:1);
            thumb.MouseEnter+=delegate{size();};thumb.MouseLeave+=delegate{size();};
            thumb.DragStarted+=delegate{size();};thumb.DragCompleted+=delegate{size();};
            slider.ValueChanged+=(o,e)=>{
                if(!slider.IsLoaded||track.ActualWidth<=thumb.ActualWidth||slider.Maximum<=slider.Minimum)return;
                double unit=(track.ActualWidth-thumb.ActualWidth)/(slider.Maximum-slider.Minimum);
                double dx=(e.OldValue-e.NewValue)*unit+slide.X;
                double width=(e.NewValue-slider.Minimum)*unit;
                if(thumb.IsDragging)dx=0;
                Glide(slide,TranslateTransform.XProperty,0,130,dx);
                Glide(scale,ScaleTransform.ScaleXProperty,1,130,width<1?1:Math.Max(0,1+dx/width));
            };
        };
    }
}
