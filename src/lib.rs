use zed_extension_api::{self as zed, Result, SlashCommand, SlashCommandOutput, SlashCommandOutputSection};
use std::path::Path;

struct ImgPrev;

impl zed::Extension for ImgPrev {
  fn new() -> Self { ImgPrev }
}

// 注册一条斜杠命令 /imgprev
impl SlashCommand for ImgPrev {
  fn name(&self) -> String { "imgprev".into() }
  fn description(&self) -> String { "预览当前选中的图片".into() }

  fn run(
    &mut self,
    argument: &str,
    _worktree: &zed::Worktree,
  ) -> Result<SlashCommandOutput> {
    let path = argument.trim();
    if !path.ends_with(".png") && !path.ends_with(".jpg") && !path.ends_with(".gif") {
      return Ok(SlashCommandOutput {
        text: "只支持 png/jpg/gif".into(),
        sections: vec![],
      });
    }

    let ascii = img_to_ascii(path, 80)?;   // 宽 80 字符
    Ok(SlashCommandOutput {
      text: ascii,
      sections: vec![SlashCommandOutputSection {
        label: format!("预览: {}", path),
        range: 0..ascii.len(),
      }],
    })
  }
}

// 把图片转成 ASCII
fn img_to_ascii(path: &str, width: u32) -> Result<String> {
  let img = image::open(path).map_err(|e| format!("打开图片失败: {}", e))?;
  let img = img.resize(width, width*10, image::imageops::FilterType::CatmullRom);
  let (w, h) = (img.width(), img.height());
  let mut out = String::with_capacity((w*h) as usize);

  // 简单灰度映射
  let chars = " .:-=+*#%@";
  for y in 0..h {
    for x in 0..w {
      let p = img.get_pixel(x, y);
      let gray = (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32) as u8;
      let idx = (gray as usize * chars.len()) / 256;
      out.push(chars.chars().nth(idx).unwrap());
    }
    out.push('\n');
  }
  Ok(out)
}

// 注册
zed::register_extension!(ImgPrev);
