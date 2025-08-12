Code|Name|Desecription
-|-|-
0 | InteractionError | Impossible screen interaction fault
1 | LanguageLoading | Loading language failed
100 | MachineInfoWriting | Writing machine/config/language to the inner storage
101 | MachineInfoReading | Ready machine/config/language from the inner storage
102 | MachineInfoInitializing | First boot failed to initialize
103 | ScreenInitialization | Screen calibraiton could not be written and/or done
104 | ScreenCalibrations | Reading screen calibrations
106 | ConfigInitialization | Could not initialize machine config.
200 | Config | Configuration is faulty but config exists in firmware
201 | MotorInitialization | Motor faulty but can retry
202 | MotorRunning | Motor running faulty but can retry
203 | DomRenderError | Dom render frame errored but can retry
204 | Screen | Screen interaction frame error but can retry


- 00x errors are unrecoverable in session but known (our errors).
- 10x errors are unrecoverable and extern (errors originated from libraries).
- 20x errors are recoverable (/ignorable)