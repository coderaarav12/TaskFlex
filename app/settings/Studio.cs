using System;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Input;
using System.Windows.Automation;

partial class TaskFlex {
    void EnableKey(Border b,string name,Action invoke){
        if(String.IsNullOrEmpty(name))return;
        b.Focusable=true;AutomationProperties.SetName(b,name);
        b.KeyDown+=(s,e)=>{
            if(e.Key!=Key.Space&&e.Key!=Key.Enter)return;
            e.Handled=true;

            invoke();
        };
    }

}
