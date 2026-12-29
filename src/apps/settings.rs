//! Unified Quick Settings Hub definitions and legacy Windows .cpl applet catalog.

pub const LEGACY_APPLETS: &[(&str, &str)] = &[
    ("Network Connections", "ncpa.cpl"),
    ("Sound Devices", "mmsys.cpl"),
    ("Power Options", "powercfg.cpl"),
    ("Programs & Features", "appwiz.cpl"),
    ("System Properties", "sysdm.cpl"),
    ("Display Settings", "desk.cpl"),
];
