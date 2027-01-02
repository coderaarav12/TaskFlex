using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;

partial class TaskFlex {
    UIElement PageSymbol(int index){
        if(SystemParameters.HighContrast)return PrefIcon(prefGlyphs[index]);
        var v=new Canvas{Width=24,Height=24,IsHitTestVisible=false};
        var sky=Fade("#71DEFF","#39AEFF","#146DE6");
        var violet=Fade("#CE9DFF","#A276F5","#7650DA");
        var sea=Fade("#6AF5E8","#2AC5BD","#0B988E");
        var gold=Fade("#FFDF85","#FFB742","#EB7822");
        if(index==14){
            Rect(v,1,3,22,17,Fade("#C19AFF","#9261EB","#5938A8"),3);
            Put(v,new Path{Data=Geometry.Parse("M 1,15 L 6,10 Q 7,9 8,10 L 15,18 L 22,12 L 23,13 L 23,17 Q 23,20 20,20 L 4,20 Q 1,20 1,17 Z"),Fill=ColorOf("#784850B0")},0,0);
            Put(v,new Path{Data=Geometry.Parse("M 9.5,7.5 L 16.5,11.5 L 9.5,15.5 Z"),Fill=Brushes.White},0,0);
            return v;
        }
        if(index>8){
            var icon=PrefIcon(prefGlyphs[index],19);
            icon.Foreground=new Brush[]{violet,sky,gold,sea,sky}[index-9];
            Put(v,icon,2,1);return v;
        }
        switch(index){
            case 0:
                Rect(v,10,16,4,5,ColorOf("#858F9E"),.6);
                Rect(v,6,20,12,1.7,ColorOf("#B0BACB"),.85);
                Rect(v,1,3,22,15,Fade("#8AE4FF","#539FF1","#3062BE"),2.5);
                Rect(v,2.5,4.5,19,12,Fade("#176AE4","#27A9FD","#6ADDFE"),1);
                Rect(v,3,13,18,3,ColorOf("#AA0B2E72"),.8);
                for(int i=0;i<3;i++)Rect(v,8+i*3,13.6,1.7,1.7,Brushes.White,.4);
                break;
            case 1:
                Put(v,new Path{Data=Geometry.Parse("M 3,17 C 5,9 11,16 8,20 C 6,23 2,21 1,22 C 3,20 2,19 3,17 Z"),Fill=gold},0,0);
                Put(v,new Path{Data=Geometry.Parse("M 7,13 L 17,2 Q 20,-1 22,2 Q 23,4 21,6 L 11,17 Z"),Fill=new LinearGradientBrush(ColorOf("#FF9E51").Color,ColorOf("#F54283").Color,50)},0,0);
                Put(v,new Path{Data=Geometry.Parse("M 5,14 L 9,10 L 14,15 L 10,19 Q 10,15 5,14 Z"),Fill=Fade("#F5FAFF","#BBC7DE","#7386A7")},0,0);
                break;
            case 2:
                Rect(v,2,2,9,9,sky,2);Rect(v,13,2,9,9,violet,2);
                Rect(v,2,13,9,9,sea,2);Rect(v,13,13,9,9,gold,2);
                break;
            case 3:
                Rect(v,1.5,3,21,18,violet,3);Rect(v,3.5,5,6,14,ColorOf("#E9DAFF"),1.4);
                Rect(v,11,5,9.5,6,ColorOf("#7253C5"),1.4);Rect(v,11,12.5,9.5,6.5,ColorOf("#BFD2FF"),1.4);
                break;
            case 4:
                Line(v,3,21,13,11,ColorOf("#A2B5CB"),2.3);
                Put(v,new Path{Data=Geometry.Parse("M 3,11 Q 3,9 8,9 L 13,5 L 12,3 Q 11,1 14,1 L 23,10 Q 23,13 21,12 L 19,11 L 15,16 Q 15,21 13,21 Z"),Fill=Fade("#FFB5AC","#FE6C79","#D5315B")},0,0);
                Line(v,14,3,21,10,ColorOf("#FFD0C6"),1.6);
                break;
            case 5:
                for(int i=0;i<4;i++)Rect(v,2+i%2*10.7,2+i/2*10.7,9.4,9.4,i==0||i==3?sky:Fade("#63C6FE","#2396FC","#1467DC"),.8);
                break;
            case 6:
                Rect(v,7,1.5,10,10,sea,5);
                Put(v,new Path{Data=Geometry.Parse("M 5,13 H 19 Q 22,13 22,16 C 22,25 2,25 2,16 Q 2,13 5,13 Z"),Fill=sea},0,0);
                break;
            case 8:
                Rect(v,2,2,20,20,sky,10);
                Rect(v,10.7,5.5,2.6,2.6,Brushes.White,1.3);
                Rect(v,10.8,10,2.4,8,Brushes.White,1.2);
                break;
            default:
                Rect(v,9,17,6,6,ColorOf("#EF843B"),3);
                Put(v,new Path{Data=Geometry.Parse("M 10,4 C 4,5 6,13 3,16 Q 1,19 5,19 H 19 Q 23,19 21,16 C 18,13 20,5 14,4 C 14,0 10,0 10,4 Z"),Fill=gold},0,0);
                Line(v,6,17,18,17,ColorOf("#FFE194"),1.4);
                break;
        }
        return v;
    }
}
