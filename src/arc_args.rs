#[derive(Debug, clap::Parser)]
#[command(about, author, version)]
pub struct ARCArgs {
    /// The width to set the display to before launching the application
    #[arg(long, requires = "command", required_unless_present_any = ["list_displays", "json"])]
    pub width: Option<u16>,
    /// The height to set the display to before launching the application
    #[arg(long, requires = "command", required_unless_present_any = ["list_displays", "json"])]
    pub height: Option<u16>,
    /// Sets the display/monitor index
    #[arg(
        short,
        long,
        visible_alias = "monitor",
        visible_short_alias = 'm',
        requires = "command"
    )]
    pub display: Option<u8>,

    /// This will list all connected display's, their id's, and their current resolutions
    #[arg(long, conflicts_with = "display", conflicts_with = "width", conflicts_with = "height")]
    pub list_displays: bool,

    /// Outputs the result as JSON
    #[arg(long, requires = "list_displays")]
    pub json: bool,

    pub command: Option<String>,
}
