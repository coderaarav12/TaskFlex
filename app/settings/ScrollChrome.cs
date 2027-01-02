using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Shapes;

partial class TaskFlex {
    // The ScrollViewer still owns wheel, keyboard, paging and UI Automation.
    // Keep a full-size pointer target while drawing a narrower indicator.
    static ControlTemplate slimScroll;
    void UseSlimScroll(FrameworkElement host){
        if(slimScroll==null)slimScroll=(ControlTemplate)XamlReader.Parse(@"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='ScrollBar'>
 <Grid Background='Transparent' Width='16' Margin='0,2'>
  <Grid.RowDefinitions>
   <RowDefinition Height='16'/><RowDefinition Height='*'/><RowDefinition Height='16'/>
  </Grid.RowDefinitions>
  <Border x:Name='rail' Grid.RowSpan='3' Background='{DynamicResource ScrollTint}' Opacity='0' CornerRadius='7'/>
  <RepeatButton x:Name='up' Command='ScrollBar.LineUpCommand' Focusable='False' Opacity='0' AutomationProperties.Name='Scroll up'>
   <RepeatButton.Template><ControlTemplate TargetType='RepeatButton'>
    <Grid Background='Transparent'><Path Data='M0,4 L4,0 L8,4 Z' Fill='{DynamicResource ScrollTone}' VerticalAlignment='Center' HorizontalAlignment='Center'/></Grid>
   </ControlTemplate></RepeatButton.Template>
  </RepeatButton>
  <Track x:Name='PART_Track' Grid.Row='1' IsDirectionReversed='True' Orientation='Vertical' Focusable='False'>
   <Track.DecreaseRepeatButton><RepeatButton Focusable='False' Command='ScrollBar.PageUpCommand' Opacity='0'/></Track.DecreaseRepeatButton>
   <Track.IncreaseRepeatButton><RepeatButton Focusable='False' Command='ScrollBar.PageDownCommand' Opacity='0'/></Track.IncreaseRepeatButton>
   <Track.Thumb>
    <Thumb x:Name='grip' Focusable='False' Background='{DynamicResource ScrollTone}' Tag='3' Opacity='0.65'>
     <Thumb.Template><ControlTemplate TargetType='Thumb'>
      <Grid Background='Transparent'>
       <Border Width='{Binding Tag,RelativeSource={RelativeSource TemplatedParent}}' HorizontalAlignment='Center' CornerRadius='4' Background='{TemplateBinding Background}'/>
      </Grid>
     </ControlTemplate></Thumb.Template>
    </Thumb>
   </Track.Thumb>
  </Track>
  <RepeatButton x:Name='down' Grid.Row='2' Command='ScrollBar.LineDownCommand' Focusable='False' Opacity='0' AutomationProperties.Name='Scroll down'>
   <RepeatButton.Template><ControlTemplate TargetType='RepeatButton'>
    <Grid Background='Transparent'><Path Data='M0,0 L4,4 L8,0 Z' Fill='{DynamicResource ScrollTone}' VerticalAlignment='Center' HorizontalAlignment='Center'/></Grid>
   </ControlTemplate></RepeatButton.Template>
  </RepeatButton>
 </Grid>
 <ControlTemplate.Triggers>
  <Trigger Property='IsMouseOver' Value='True'>
   <Setter TargetName='rail' Property='Opacity' Value='1'/>
   <Setter TargetName='up' Property='Opacity' Value='0.85'/>
   <Setter TargetName='down' Property='Opacity' Value='0.85'/>
   <Setter TargetName='grip' Property='Tag' Value='6'/>
   <Setter TargetName='grip' Property='Opacity' Value='0.9'/>
  </Trigger>
  <Trigger SourceName='grip' Property='IsDragging' Value='True'>
   <Setter TargetName='grip' Property='Tag' Value='6'/>
   <Setter TargetName='grip' Property='Opacity' Value='1'/>
  </Trigger>
 </ControlTemplate.Triggers>
</ControlTemplate>");
        var s=new Style(typeof(ScrollBar));
        s.Setters.Add(new Setter(Control.TemplateProperty,slimScroll));
        s.Setters.Add(new Setter(FrameworkElement.WidthProperty,16.0));
        s.Setters.Add(new Setter(UIElement.FocusableProperty,false));
        host.Resources[typeof(ScrollBar)]=s;
        host.Resources["ScrollTint"]=PrefHover;
        host.Resources["ScrollTone"]=PrefMuted;
    }
    FrameworkElement Chevron(){
        var mark=new Path{Data=Geometry.Parse("M 1,1 L 5.5,5.5 L 1,10"),Stroke=PrefMuted,StrokeThickness=1.45,
            StrokeLineJoin=PenLineJoin.Round,StrokeStartLineCap=PenLineCap.Round,StrokeEndLineCap=PenLineCap.Round,
            HorizontalAlignment=HorizontalAlignment.Center,VerticalAlignment=VerticalAlignment.Center};
        return mark;
    }
}
