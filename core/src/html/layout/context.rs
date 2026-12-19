use crate::character::{BitmapCharacter, Character};
use crate::context::{RenderContext, UpdateContext};
use crate::font::{DefaultFont, Font, FontType};
use gc_arena::{Gc, Mutation};
use ruffle_common::tag_utils::SwfMovie;
use ruffle_wstr::WStr;

/// Provides access to the font resolution operations needed to lay out text,
/// common to both `UpdateContext` and `RenderContext`.
pub trait LayoutContext<'gc> {
    /// Retrieve the current GC context.
    fn gc(&self) -> &'gc Mutation<'gc>;

    /// Find an embedded font by its name and parameters.
    fn get_embedded_font_by_name(
        &self,
        name: &str,
        font_type: FontType,
        is_bold: bool,
        is_italic: bool,
        movie: Option<SwfMovie<'gc>>,
    ) -> Option<Font<'gc>>;

    /// Returns the default font implementations behind a built-in name.
    fn default_font(&mut self, name: DefaultFont, is_bold: bool, is_italic: bool)
    -> Vec<Font<'gc>>;

    /// Returns the device font(s) best matching the given name and parameters.
    fn get_or_sort_device_fonts(
        &mut self,
        name: &str,
        is_bold: bool,
        is_italic: bool,
    ) -> Vec<Font<'gc>>;

    /// Find the bitmap for an `<img src="...">` in HTML text: either a dynamic Scaleform URL
    /// (`img://` or `imgps://`, resolved through [`crate::backend::ui::UiBackend::load_html_image`])
    /// or a bitmap exported by `movie` under that linkage name.
    fn get_bitmap_for_image(
        &mut self,
        movie: SwfMovie<'gc>,
        name: &WStr,
    ) -> Option<Gc<'gc, BitmapCharacter<'gc>>>;
}

/// Resolves an HTML `<img>` `src`: dynamic Scaleform URLs (`img://` / `imgps://`, matching
/// `GFxEditTextCharacter::ProcessImageTags`) go to the host backend; everything else looks up
/// the bitmap exported by `movie` as `name`.
fn bitmap_for_image<'gc>(
    library: &mut crate::library::Library<'gc>,
    ui: &dyn crate::backend::ui::UiBackend,
    renderer: &mut dyn ruffle_render::backend::RenderBackend,
    mc: &Mutation<'gc>,
    movie: SwfMovie<'gc>,
    name: &WStr,
) -> Option<Gc<'gc, BitmapCharacter<'gc>>> {
    let utf8 = name.to_utf8_lossy();
    if (utf8.len() >= 6 && utf8[..6].eq_ignore_ascii_case("img://"))
        || (utf8.len() >= 8 && utf8[..8].eq_ignore_ascii_case("imgps://"))
    {
        return library.get_or_load_html_image(&utf8, ui, renderer, mc);
    }
    match library
        .library_for_movie(movie)?
        .character_by_export_name(name)?
    {
        (_, Character::Bitmap(bitmap)) => Some(bitmap),
        _ => None,
    }
}

impl<'gc> LayoutContext<'gc> for UpdateContext<'gc> {
    #[inline(always)]
    fn gc(&self) -> &'gc Mutation<'gc> {
        self.gc_context
    }

    fn get_embedded_font_by_name(
        &self,
        name: &str,
        font_type: FontType,
        is_bold: bool,
        is_italic: bool,
        movie: Option<SwfMovie<'gc>>,
    ) -> Option<Font<'gc>> {
        self.library
            .get_embedded_font_by_name(name, font_type, is_bold, is_italic, movie)
    }

    fn default_font(
        &mut self,
        name: DefaultFont,
        is_bold: bool,
        is_italic: bool,
    ) -> Vec<Font<'gc>> {
        self.library.default_font(
            name,
            is_bold,
            is_italic,
            self.ui,
            self.renderer,
            self.gc_context,
        )
    }

    fn get_or_sort_device_fonts(
        &mut self,
        name: &str,
        is_bold: bool,
        is_italic: bool,
    ) -> Vec<Font<'gc>> {
        self.library.get_or_sort_device_fonts(
            name,
            is_bold,
            is_italic,
            self.ui,
            self.renderer,
            self.gc_context,
        )
    }

    fn get_bitmap_for_image(
        &mut self,
        movie: SwfMovie<'gc>,
        name: &WStr,
    ) -> Option<Gc<'gc, BitmapCharacter<'gc>>> {
        bitmap_for_image(
            self.library,
            self.ui,
            self.renderer,
            self.gc_context,
            movie,
            name,
        )
    }
}

impl<'gc> LayoutContext<'gc> for RenderContext<'_, 'gc> {
    #[inline(always)]
    fn gc(&self) -> &'gc Mutation<'gc> {
        self.gc_context
    }

    fn get_embedded_font_by_name(
        &self,
        name: &str,
        font_type: FontType,
        is_bold: bool,
        is_italic: bool,
        movie: Option<SwfMovie<'gc>>,
    ) -> Option<Font<'gc>> {
        self.library
            .get_embedded_font_by_name(name, font_type, is_bold, is_italic, movie)
    }

    fn default_font(
        &mut self,
        name: DefaultFont,
        is_bold: bool,
        is_italic: bool,
    ) -> Vec<Font<'gc>> {
        self.library.default_font(
            name,
            is_bold,
            is_italic,
            self.ui,
            self.renderer,
            self.gc_context,
        )
    }

    fn get_or_sort_device_fonts(
        &mut self,
        name: &str,
        is_bold: bool,
        is_italic: bool,
    ) -> Vec<Font<'gc>> {
        self.library.get_or_sort_device_fonts(
            name,
            is_bold,
            is_italic,
            self.ui,
            self.renderer,
            self.gc_context,
        )
    }

    fn get_bitmap_for_image(
        &mut self,
        movie: SwfMovie<'gc>,
        name: &WStr,
    ) -> Option<Gc<'gc, BitmapCharacter<'gc>>> {
        bitmap_for_image(
            self.library,
            self.ui,
            self.renderer,
            self.gc_context,
            movie,
            name,
        )
    }
}
