use crate::{NativeView, View, EnvMarker};
use objc2::rc::Retained;
use objc2_foundation::MainThreadMarker;
use objc2_ui_kit::{UIEdgeInsets, UIView};

/// Represents padding values for all four edges
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeInsets {
    pub top: f64,
    pub leading: f64,
    pub bottom: f64,
    pub trailing: f64,
}

impl EdgeInsets {
    /// Create padding with the same value on all edges
    pub fn all(value: f64) -> Self {
        Self {
            top: value,
            leading: value,
            bottom: value,
            trailing: value,
        }
    }

    /// Create padding with horizontal and vertical values
    pub fn symmetric(horizontal: f64, vertical: f64) -> Self {
        Self {
            top: vertical,
            leading: horizontal,
            bottom: vertical,
            trailing: horizontal,
        }
    }

    /// Create padding with only horizontal (leading/trailing) values
    pub fn horizontal(value: f64) -> Self {
        Self {
            top: 0.0,
            leading: value,
            bottom: 0.0,
            trailing: value,
        }
    }

    /// Create padding with only vertical (top/bottom) values
    pub fn vertical(value: f64) -> Self {
        Self {
            top: value,
            leading: 0.0,
            bottom: value,
            trailing: 0.0,
        }
    }

    /// Create padding with specific values for each edge
    pub fn only(top: f64, leading: f64, bottom: f64, trailing: f64) -> Self {
        Self {
            top,
            leading,
            bottom,
            trailing,
        }
    }

    /// No padding (zero on all edges)
    pub fn zero() -> Self {
        Self {
            top: 0.0,
            leading: 0.0,
            bottom: 0.0,
            trailing: 0.0,
        }
    }
}

impl Default for EdgeInsets {
    fn default() -> Self {
        Self::zero()
    }
}

#[cfg(target_os = "ios")]
impl From<EdgeInsets> for UIEdgeInsets {
    fn from(insets: EdgeInsets) -> Self {
        UIEdgeInsets {
            top: insets.top,
            left: insets.leading,
            bottom: insets.bottom,
            right: insets.trailing,
        }
    }
}

/// A wrapper view that adds padding around another view
pub struct PaddedView {
    inner_view: Box<dyn View>,
    padding: EdgeInsets,
    container_view: Retained<UIView>,
}

impl PaddedView {
    pub fn new(mtm: MainThreadMarker, inner_view: Box<dyn View>, padding: EdgeInsets) -> Self {
        let container_view = UIView::new(mtm);

        Self {
            inner_view,
            padding,
            container_view,
        }
    }
}

impl View for PaddedView {
    fn raw_view(&self) -> Box<&NativeView> {
        let inner = self.inner_view.raw_view();

        // Add the inner view to the container
        self.container_view.addSubview(inner.as_ref());

        // Disable autoresizing mask translation to use constraints
        inner.setTranslatesAutoresizingMaskIntoConstraints(false);

        // Apply padding as constraints
        let top_constraint = inner
            .topAnchor()
            .constraintEqualToAnchor_constant(&self.container_view.topAnchor(), self.padding.top);
        let leading_constraint = inner.leadingAnchor().constraintEqualToAnchor_constant(
            &self.container_view.leadingAnchor(),
            self.padding.leading,
        );
        let bottom_constraint = self
            .container_view
            .bottomAnchor()
            .constraintEqualToAnchor_constant(&inner.bottomAnchor(), self.padding.bottom);
        let trailing_constraint = self
            .container_view
            .trailingAnchor()
            .constraintEqualToAnchor_constant(&inner.trailingAnchor(), self.padding.trailing);

        top_constraint.setActive(true);
        leading_constraint.setActive(true);
        bottom_constraint.setActive(true);
        trailing_constraint.setActive(true);

        Box::new(self.container_view.as_ref())
    }

    fn kind(&self) -> String {
        format!("PaddedView({})", self.inner_view.kind())
    }
}
/// Extension trait for adding padding to any View
pub trait ViewPaddingExt: View + Sized + 'static {
    /// Add uniform padding on all edges
    fn padding(self, value: f64, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), EdgeInsets::all(value))
    }

    /// Add custom padding using EdgeInsets
    fn padding_insets(self, insets: EdgeInsets, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), insets)
    }

    /// Add symmetric padding (horizontal and vertical)
    fn padding_symmetric(self, horizontal: f64, vertical: f64, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), EdgeInsets::symmetric(horizontal, vertical))
    }

    /// Add horizontal padding only
    fn padding_horizontal(self, value: f64, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), EdgeInsets::horizontal(value))
    }

    /// Add vertical padding only
    fn padding_vertical(self, value: f64, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), EdgeInsets::vertical(value))
    }

    /// Add specific padding for each edge
    fn padding_only(self, top: f64, leading: f64, bottom: f64, trailing: f64, mtm: EnvMarker) -> PaddedView {
        PaddedView::new(mtm, Box::new(self), EdgeInsets::only(top, leading, bottom, trailing))
    }
}

// Implement the padding extension for all types that implement View
impl<T: View + Sized + 'static> ViewPaddingExt for T {}

