using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;

partial class TaskFlex {
    bool light,checking;
    Brush ink { get {return ColorOf(light?"#171717":"#F7F7F7");} }
    static SolidColorBrush ColorOf(string c){return new SolidColorBrush((Color)ColorConverter.ConvertFromString(c));}
    LinearGradientBrush Fade(string start,string middle,string end){
        var b=new LinearGradientBrush{StartPoint=new Point(0,0),EndPoint=new Point(.12,1)};
        b.GradientStops.Add(new GradientStop(ColorOf(start).Color,0));b.GradientStops.Add(new GradientStop(ColorOf(middle).Color,.48));b.GradientStops.Add(new GradientStop(ColorOf(end).Color,1));return b;
    }
    void Put(Canvas c,UIElement element,double x,double y){Canvas.SetLeft(element,x);Canvas.SetTop(element,y);c.Children.Add(element);}
    void Text(Canvas c,string s,double x,double y,double size,Brush color,bool bold=false,double width=0,bool glyph=false){
        var t=Label(s??"",size,color,glyph);t.FontWeight=bold?FontWeights.SemiBold:FontWeights.Normal;
        t.TextTrimming=TextTrimming.CharacterEllipsis;t.Width=Math.Max(1,width>0?width:c.Width-x);Put(c,t,x,y);
    }
    void Rect(Canvas c,double x,double y,double w,double h,Brush b,double radius=3){
        Put(c,new Rectangle{Width=Math.Max(0,w),Height=Math.Max(0,h),Fill=b,RadiusX=radius,RadiusY=radius},x,y);
    }
    void Line(Canvas c,double x,double y,double a,double b,Brush color,double thick=1.6){
        c.Children.Add(new Line{X1=x,Y1=y,X2=a,Y2=b,Stroke=color,StrokeThickness=thick,StrokeStartLineCap=PenLineCap.Round,StrokeEndLineCap=PenLineCap.Round});
    }
    TextBlock Label(string text,double size,Brush color,bool glyph=false){
        return new TextBlock{Text=text,FontSize=size,Foreground=color,FontFamily=new FontFamily(glyph?"Segoe Fluent Icons":"Segoe UI Variable Display, Segoe UI"),HorizontalAlignment=HorizontalAlignment.Center,VerticalAlignment=VerticalAlignment.Center};
    }
}
