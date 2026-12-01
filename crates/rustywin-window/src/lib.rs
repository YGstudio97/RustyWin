//! Window configuration and native window attribute conversion.

use std::{fs::File, io::BufReader, path::Path};

use winit::{dpi::LogicalSize, window::WindowAttributes};

/// A validated PNG window icon ready to apply to a native window.
#[derive(Clone, Debug)]
pub struct WindowIcon(winit::window::Icon);

impl WindowIcon {
    /// Loads an icon from a PNG file and converts it to native RGBA pixels.
    pub fn from_png(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let file = File::open(path)
            .map_err(|error| format!("cannot open icon {}: {error}", path.display()))?;
        let mut decoder = png::Decoder::new(BufReader::new(file));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder
            .read_info()
            .map_err(|error| format!("cannot decode PNG icon {}: {error}", path.display()))?;
        let dimensions = reader.info();
        let (width, height) = (dimensions.width, dimensions.height);
        if width == 0 || height == 0 || width > 1024 || height > 1024 {
            return Err(format!(
                "icon dimensions {width}x{height} are invalid or exceed 1024x1024"
            ));
        }
        let buffer_size = reader
            .output_buffer_size()
            .ok_or_else(|| "icon dimensions overflow the decoder buffer size".to_owned())?;
        if buffer_size > 4 * 1024 * 1024 {
            return Err("decoded icon exceeds the 4 MiB pixel limit".to_owned());
        }
        let mut buffer = vec![0; buffer_size];
        let output = reader
            .next_frame(&mut buffer)
            .map_err(|error| format!("cannot decode PNG icon {}: {error}", path.display()))?;
        let rgba = to_rgba(&buffer[..output.buffer_size()], output.color_type)?;
        let icon = winit::window::Icon::from_rgba(rgba, width, height)
            .map_err(|error| format!("invalid PNG icon {}: {error}", path.display()))?;
        Ok(Self(icon))
    }

    fn native(&self) -> winit::window::Icon {
        self.0.clone()
    }
}

fn to_rgba(pixels: &[u8], color: png::ColorType) -> Result<Vec<u8>, String> {
    match color {
        png::ColorType::Rgba => Ok(pixels.to_vec()),
        png::ColorType::Rgb => Ok(pixels
            .chunks_exact(3)
            .flat_map(|pixel| [pixel[0], pixel[1], pixel[2], 255])
            .collect()),
        png::ColorType::Grayscale => Ok(pixels
            .iter()
            .flat_map(|pixel| [*pixel, *pixel, *pixel, 255])
            .collect()),
        png::ColorType::GrayscaleAlpha => Ok(pixels
            .chunks_exact(2)
            .flat_map(|pixel| [pixel[0], pixel[0], pixel[0], pixel[1]])
            .collect()),
        png::ColorType::Indexed => {
            Err("indexed PNG icon was not expanded by the decoder".to_owned())
        }
    }
}

/// Configuration for a native application window.
#[derive(Clone, Debug)]
pub struct Window {
    title: String,
    width: u32,
    height: u32,
    min_size: Option<(u32, u32)>,
    max_size: Option<(u32, u32)>,
    resizable: bool,
    visible: bool,
    icon: Option<WindowIcon>,
}

impl Window {
    /// Creates a window configuration with an 800 × 600 client area.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: 800,
            height: 600,
            min_size: None,
            max_size: None,
            resizable: true,
            visible: true,
            icon: None,
        }
    }

    /// Sets the requested client size in logical pixels.
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Sets the minimum client size in logical pixels.
    pub fn min_size(mut self, width: u32, height: u32) -> Self {
        self.min_size = Some((width, height));
        self
    }

    /// Sets the maximum client size in logical pixels.
    pub fn max_size(mut self, width: u32, height: u32) -> Self {
        self.max_size = Some((width, height));
        self
    }

    /// Controls whether the user can resize the window.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Controls whether the window is shown when created.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Sets the native window icon.
    pub fn icon(mut self, icon: WindowIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Returns the configured window title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Converts this configuration to native window attributes for the runtime.
    #[doc(hidden)]
    pub fn native_attributes(&self) -> WindowAttributes {
        let mut attributes = WindowAttributes::default()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(self.width, self.height))
            .with_resizable(self.resizable)
            .with_visible(self.visible);
        if let Some((width, height)) = self.min_size {
            attributes = attributes.with_min_inner_size(LogicalSize::new(width, height));
        }
        if let Some((width, height)) = self.max_size {
            attributes = attributes.with_max_inner_size(LogicalSize::new(width, height));
        }
        if let Some(icon) = &self.icon {
            attributes = attributes.with_window_icon(Some(icon.native()));
        }
        attributes
    }
}

#[cfg(test)]
mod tests {
    use super::{Window, WindowIcon};

    #[test]
    fn builder_keeps_window_settings() {
        let window = Window::new("Test")
            .size(1024, 768)
            .min_size(320, 240)
            .max_size(1920, 1080)
            .resizable(false)
            .visible(false);
        assert_eq!(window.title(), "Test");
        assert_eq!((window.width, window.height), (1024, 768));
        assert_eq!(window.min_size, Some((320, 240)));
        assert_eq!(window.max_size, Some((1920, 1080)));
        assert!(!window.resizable);
        assert!(!window.visible);
    }

    #[test]
    fn png_icon_loads_real_rgba_data_and_rejects_missing_files() {
        use std::{
            fs::{self, File},
            time::SystemTime,
        };

        let unique = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rustywin-icon-{unique}.png"));
        let file = File::create(&path).unwrap();
        let mut encoder = png::Encoder::new(file, 1, 1);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&[255, 0, 0, 255])
            .unwrap();

        let icon = WindowIcon::from_png(&path).unwrap();
        let attributes = Window::new("Icon test").icon(icon).native_attributes();
        assert!(attributes.window_icon.is_some());
        fs::remove_file(&path).unwrap();
        assert!(WindowIcon::from_png(&path).is_err());
    }
}
