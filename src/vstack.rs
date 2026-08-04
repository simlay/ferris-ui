use crate::{EdgeInsets, View};
use objc2::rc::Retained;
use objc2_foundation::MainThreadMarker;
use objc2_ui_kit::{
    UIColor, UILayoutConstraintAxis, UIStackView, UIStackViewAlignment,
    UIStackViewDistribution, UIView,
};

type VStackChildren = Vec<Box<dyn View>>;
pub struct VStack {
    children: VStackChildren,
    stack_view: Retained<UIStackView>,
    padding: EdgeInsets,
}

impl VStack {
    pub fn new(mtm: MainThreadMarker, children: VStackChildren) -> Self {
        let stack_view = UIStackView::new(mtm);

        Self {
            children,
            stack_view,
            padding: EdgeInsets::zero(),
        }
    }

    /*
    /// Set custom padding using EdgeInsets
    pub fn with_padding(mut self, padding: EdgeInsets) -> Self {
        self.padding = padding;
        self
    }

    /// Set uniform padding on all edges
    pub fn with_padding_all(mut self, value: f64) -> Self {
        self.padding = EdgeInsets::all(value);
        self
    }

    /// Set symmetric padding (horizontal and vertical)
    pub fn with_padding_symmetric(mut self, horizontal: f64, vertical: f64) -> Self {
        self.padding = EdgeInsets::symmetric(horizontal, vertical);
        self
    }

    /// Set horizontal padding only
    pub fn with_padding_horizontal(mut self, value: f64) -> Self {
        self.padding = EdgeInsets::horizontal(value);
        self
    }

    /// Set vertical padding only
    pub fn with_padding_vertical(mut self, value: f64) -> Self {
        self.padding = EdgeInsets::vertical(value);
        self
    }

    /// Set specific padding for each edge
    pub fn with_padding_only(mut self, top: f64, leading: f64, bottom: f64, trailing: f64) -> Self {
        self.padding = EdgeInsets::only(top, leading, bottom, trailing);
        self
    }
    */
}

impl View for VStack {
    fn raw_view(&self) -> Box<&UIView> {
        for child in &self.children {
            let ui_child = child.raw_view();

            // TODO: Make this debug/feature flagged.
            let layer = ui_child.layer();
            layer.setBorderWidth(1.);
            unsafe {
                layer.setBorderColor(Some(&UIColor::greenColor().CGColor()));
            }

            self.stack_view.addArrangedSubview(ui_child.as_ref());
            println!("CHILD {} BOUNDS{:?}", child.kind(), ui_child.bounds());
        }

        // Set layout margins using the component's padding fields
        // Set up the stack view layout properties
        self.stack_view.setAxis(UILayoutConstraintAxis::Vertical);
        self.stack_view.setAlignment(UIStackViewAlignment::Fill);
        self.stack_view.setDistribution(UIStackViewDistribution::Fill);
        self.stack_view.setSpacing(0.);

        // Set layout margins using the component's padding fields
        self.stack_view.setLayoutMargins(self.padding.into());

        // Enable layout margins relative arrangement so the margins are actually applied
        self.stack_view.setLayoutMarginsRelativeArrangement(true);
        let layer = self.stack_view.layer();
        layer.setBorderWidth(1.);
        println!("Vstack BOUNDS: {:?}", layer.bounds());
        unsafe {
            layer.setBorderColor(Some(&UIColor::redColor().CGColor()));
        }
        // Verify the margins are being set on the stack view
        let margins = self.stack_view.layoutMargins();
        println!("VStack layout margins set: top={:.1}, left={:.1}, bottom={:.1}, right={:.1}",
                 margins.top, margins.left, margins.bottom, margins.right);

        // Debug output to verify margins are being set
        println!("VStack margins set: top={:.1}, leading={:.1}, bottom={:.1}, trailing={:.1}",
                 self.padding.top, self.padding.leading, self.padding.bottom, self.padding.trailing);

        Box::new(self.stack_view.as_ref())
    }
}
