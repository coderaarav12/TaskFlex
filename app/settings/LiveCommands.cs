using System;
using System.IO;
using System.Linq;
using System.Globalization;

static class LiveCommands {
    static bool IsLocalPath(string file){
        return !String.IsNullOrWhiteSpace(file)&&file.Length>3&&Char.IsLetter(file[0])&&
            file[1]==':'&&file[2]=='\\'&&file.IndexOfAny(Path.GetInvalidPathChars())<0&&
            file.IndexOf(':',2)<0&&file.IndexOf('"')<0;
    }
    public static bool IsController(string file){
        return IsLocalPath(file)&&
            new[]{"lively.exe","livelycu.exe"}.Contains(Path.GetFileName(file),StringComparer.OrdinalIgnoreCase);
    }
    public static bool IsVideo(string file){
        return IsLocalPath(file)&&
            new[]{".mp4",".webm",".mkv",".mov"}.Contains(Path.GetExtension(file),StringComparer.OrdinalIgnoreCase);
    }
    public static string Arguments(string action,string video,int monitor){
        if(monitor<0)throw new ArgumentOutOfRangeException("monitor");
        string screen=monitor==0?"":" --monitor "+monitor.ToString(CultureInfo.InvariantCulture);
        switch(action){
            case "apply":
                if(!IsVideo(video))throw new ArgumentException("Invalid video.");
                return "setwp --file \""+video+"\""+screen;
            case "pause":return "app --play false";
            case "resume":return "app --play true";
            case "close":
                if(monitor==0)throw new ArgumentException("Choose a numbered monitor.");
                return "closewp"+screen;
            default:throw new ArgumentException("Unsupported command.");
        }
    }
}
