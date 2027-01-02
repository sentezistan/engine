//! Command line of `sentez-studio`: an optional place to open and the headless screenshot options.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    pub assets: bool,
    pub assistant: bool,
    pub assistant_settings: bool,
    pub assistant_chat: bool,
    pub home: bool,
    pub open: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
    pub size: (u32, u32),
    pub pixels_per_point: f32,
    pub tab: Option<String>,
    pub expand: Vec<String>,
    pub open_script: Option<String>,
    pub select: Option<String>,
    pub tool: Option<String>,
    pub pivot: Option<String>,
    pub play_seconds: f32,
    pub click: Option<(f32, f32)>,
    pub right_click: Option<(f32, f32)>,
    /// Where the pointer rests after the clicks.
    pub hover: Option<(f32, f32)>,
    /// Press at the first point and hold the pointer at the second.
    pub drag: Option<((f32, f32), (f32, f32))>,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            assets: false,
            assistant: false,
            assistant_settings: false,
            assistant_chat: false,
            home: false,
            open: None,
            screenshot: None,
            size: (
                crate::config::measurement().snapshot_width,
                crate::config::measurement().snapshot_height,
            ),
            pixels_per_point: 1.0,
            tab: None,
            expand: Vec::new(),
            open_script: None,
            select: None,
            tool: None,
            pivot: None,
            play_seconds: 0.0,
            click: None,
            right_click: None,
            hover: None,
            drag: None,
        }
    }
}

fn pair<T: std::str::FromStr>(text: &str, sep: char) -> Result<(T, T), String> {
    let (a, b) = text
        .split_once(sep)
        .ok_or_else(|| sentez_types::text::fill("studio_cli.expected_a_b_got", &[&sep, &text]))?;
    let parse = |v: &str| v.parse::<T>().map_err(|_| format!("invalid number: {v}"));
    Ok((parse(a)?, parse(b)?))
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--screenshot" => out.screenshot = Some(value("--screenshot")?.into()),
            "--assistant" => out.assistant = true,
            "--assistant-chat" => {
                out.assistant = true;
                out.assistant_chat = true;
            }
            "--assistant-settings" => {
                out.assistant = true;
                out.assistant_settings = true;
            }
            "--assets" => out.assets = true,
            "--home" => out.home = true,
            "--size" => out.size = pair(&value("--size")?, 'x')?,
            "--scale" => {
                out.pixels_per_point = value("--scale")?.parse().map_err(|_| "invalid --scale")?
            }
            "--tab" => out.tab = Some(value("--tab")?),
            "--expand" => out.expand = value("--expand")?.split(',').map(str::to_owned).collect(),
            "--open-script" => out.open_script = Some(value("--open-script")?),
            "--select" => out.select = Some(value("--select")?),
            "--tool" => out.tool = Some(value("--tool")?),
            "--pivot" => out.pivot = Some(value("--pivot")?),
            "--play" => {
                out.play_seconds = value("--play")?.parse().map_err(|_| "invalid --play")?
            }
            "--click" => out.click = Some(pair(&value("--click")?, ',')?),
            "--right-click" => out.right_click = Some(pair(&value("--right-click")?, ',')?),
            "--hover" => out.hover = Some(pair(&value("--hover")?, ',')?),
            "--drag" => {
                let text = value("--drag")?;
                let parts: Vec<_> = text.split(',').collect();
                let [x0, y0, x1, y1] = parts[..] else {
                    return Err(format!("invalid --drag: {text}"));
                };
                out.drag = Some((
                    pair(&format!("{x0},{y0}"), ',')?,
                    pair(&format!("{x1},{y1}"), ',')?,
                ));
            }
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            path => out.open = Some(path.into()),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_screenshot_options() {
        let a = parse(
            args(&[
                "game.snplace",
                "--screenshot",
                "a.png",
                "--size",
                "800x600",
                "--click",
                "10,7",
            ])
            .into_iter(),
        )
        .unwrap();
        assert_eq!(a.open, Some("game.snplace".into()));
        assert_eq!(a.size, (800, 600));
        assert_eq!(a.click, Some((10.0, 7.0)));
    }

    #[test]
    fn rejects_unknown_flags() {
        assert!(parse(args(&["--nope"]).into_iter()).is_err());
    }
}
