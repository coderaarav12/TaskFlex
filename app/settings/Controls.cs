using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Markup;
using System.Windows.Shapes;
using Path=System.IO.Path;
using Forms=System.Windows.Forms;

partial class TaskFlex {
    static ControlTemplate choiceTemplate,optionTemplate;
    FrameworkElement PrefChoice(string name,string[] values,string selected,Action<string> changed){
        if(choiceTemplate==null){
            choiceTemplate=(ControlTemplate)XamlReader.Parse(@"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='ComboBox'>
  <Grid>
    <ToggleButton x:Name='Toggle' Focusable='False' ClickMode='Press' IsChecked='{Binding IsDropDownOpen,RelativeSource={RelativeSource TemplatedParent},Mode=TwoWay}' Background='{TemplateBinding Background}' BorderBrush='{TemplateBinding BorderBrush}'>
      <ToggleButton.Template><ControlTemplate TargetType='ToggleButton'>
        <Border Background='{TemplateBinding Background}' BorderBrush='{TemplateBinding BorderBrush}' CornerRadius='4' BorderThickness='1'/>
      </ControlTemplate></ToggleButton.Template>
    </ToggleButton>
    <DockPanel IsHitTestVisible='False' Margin='12,0,11,0'>
        <TextBlock x:Name='Arrow' RenderTransformOrigin='0.5,0.5' DockPanel.Dock='Right' VerticalAlignment='Center' FontSize='11' FontFamily='Segoe Fluent Icons, Segoe MDL2 Assets' Text='&#xE70D;'/>
        <ContentPresenter Content='{TemplateBinding SelectionBoxItem}' VerticalAlignment='Center'/>
    </DockPanel>
    <Popup x:Name='PART_Popup' Placement='Bottom' VerticalOffset='4' AllowsTransparency='True' IsOpen='{TemplateBinding IsDropDownOpen}' Focusable='False'>
      <Border Name='ChoiceSheet' CornerRadius='8' BorderBrush='{TemplateBinding BorderBrush}' BorderThickness='1' Padding='4' Width='{TemplateBinding ActualWidth}' Background='{DynamicResource MenuSurface}'>
        <ScrollViewer MaxHeight='320' VerticalScrollBarVisibility='Auto'><ItemsPresenter KeyboardNavigation.DirectionalNavigation='Contained'/></ScrollViewer>
      </Border>
    </Popup>
  </Grid>
  <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='Toggle' Property='Background' Value='{DynamicResource ChoiceHover}'/></Trigger>
    <Trigger Property='IsKeyboardFocusWithin' Value='True'><Setter TargetName='Toggle' Property='BorderBrush' Value='{DynamicResource FocusColor}'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>");
            optionTemplate=(ControlTemplate)XamlReader.Parse(@"
<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' TargetType='ComboBoxItem'>
  <Border Name='Root' Background='Transparent' Height='34' CornerRadius='4'>
    <Grid><Border Name='Selected' Visibility='Hidden' Width='3' Height='16' HorizontalAlignment='Left' CornerRadius='2' Background='{DynamicResource FocusColor}'/>
      <ContentPresenter Margin='12,0,6,0' VerticalAlignment='Center'/></Grid></Border>
  <ControlTemplate.Triggers>
    <Trigger Property='IsSelected' Value='True'><Setter TargetName='Selected' Property='Visibility' Value='Visible'/><Setter TargetName='Root' Property='Background' Value='{DynamicResource ChoiceHover}'/></Trigger>
    <Trigger Property='IsHighlighted' Value='True'><Setter TargetName='Root' Property='Background' Value='{DynamicResource ChoiceHover}'/></Trigger>
  </ControlTemplate.Triggers>
</ControlTemplate>");
        }
        var box=new ComboBox{Width=168,Height=33,Template=choiceTemplate,Foreground=ink,FontSize=14,Background=ColorOf(light?"#FAFAFA":"#353639"),BorderBrush=ColorOf(light?"#24000000":"#15FFFFFF")};
        UseSlimScroll(box);box.Resources["MenuSurface"]=ColorOf(light?"#FAFAFA":"#2D2E30");
        box.Resources["ChoiceHover"]=ColorOf(light?"#EAEAEA":"#404145");box.Resources["FocusColor"]=PrefAccent;
        var itemStyle=new Style(typeof(ComboBoxItem));itemStyle.Setters.Add(new Setter(Control.TemplateProperty,optionTemplate));itemStyle.Setters.Add(new Setter(Control.ForegroundProperty,ink));box.ItemContainerStyle=itemStyle;
        AutomationProperties.SetName(box,name);box.ItemsSource=values;box.SelectedItem=selected;
        box.SelectionChanged+=delegate{if(box.SelectedItem!=null)changed((string)box.SelectedItem);};
        AnimateChoices(box);
        return box;
    }
    void PrefSection(string label){
        var h=PrefText(label,15,true);h.Margin=new Thickness(0,15,0,8);prefBody.Children.Add(h);
    }
    Border PrefRow(string glyph,string name,string detail,FrameworkElement control=null,Action open=null){
        var line=new DockPanel{Margin=new Thickness(16,10,17,10),MinHeight=44};
        var icon=PrefIcon(glyph,18);icon.Width=24;icon.TextAlignment=TextAlignment.Center;icon.Margin=new Thickness(0,0,16,0);line.Children.Add(icon);
        if(open!=null&&control==null)control=Chevron();
        if(control!=null){DockPanel.SetDock(control,Dock.Right);control.VerticalAlignment=VerticalAlignment.Center;line.Children.Add(control);}
        var labels=new StackPanel{VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(0,1,12,1)};
        var title=PrefText(name);title.TextWrapping=TextWrapping.Wrap;labels.Children.Add(title);
        if(!String.IsNullOrEmpty(detail)){
            var sub=PrefText(detail,12,false,true);sub.TextWrapping=TextWrapping.Wrap;sub.Margin=new Thickness(0,2,0,0);labels.Children.Add(sub);
        }
        line.Children.Add(labels);
        var card=new Border{Background=PrefCard,BorderBrush=PrefStroke,BorderThickness=new Thickness(1),CornerRadius=new CornerRadius(5),Margin=new Thickness(0,0,0,3)};
        if(open!=null)card.Child=PrefButton(line,name,open);else card.Child=line;
        var prev=prefBody.Children.OfType<FrameworkElement>().LastOrDefault() as Border;
        if(prev!=null&&prev.Tag as string=="row"){
            prev.CornerRadius=new CornerRadius(prev.CornerRadius.TopLeft,prev.CornerRadius.TopRight,0,0);
            prev.Margin=new Thickness(0);prev.BorderThickness=new Thickness(1,1,1,0);
            card.CornerRadius=new CornerRadius(0,0,7,7);
        }else card.CornerRadius=new CornerRadius(7);
        card.Tag="row";prefBody.Children.Add(card);return card;
    }
}
