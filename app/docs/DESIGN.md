# TaskFlex architecture

The taskflex-shell crate builds TaskFlex.exe. The taskbar, Start menu, flyouts, welcome guide and keyboard routing run in the shell. It owns the application configuration and the taskbar recovery process. The platform crate provides Windows integration. The compose, shapes and motion crates provide graphics and animation.

The WPF application TaskFlex.Settings.exe shows user preferences. The shell sends it snapshots of the current settings and applies the commands it returns. Run the two executables from the same output directory.

The widget provider runs in a separate Python process. It returns readings to the shell over standard input and output. Data belongs in the configured profile directory. Test builds should set TASKFLEX_HOME to an isolated folder and TASKFLEX_TEST to 1.

Build instructions are in README.md. Licensing and modification history are in LICENSE and NOTICE.txt.
