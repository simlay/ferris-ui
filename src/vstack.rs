use crate::View;
use objc2::rc::Retained;
use objc2_foundation::MainThreadMarker;
use objc2_ui_kit::{
    UIColor, UIEdgeInsets, UILayoutConstraintAxis, UIStackView, UIStackViewAlignment,
    UIStackViewDistribution, UIView,
};

type VStackChildren = Vec<Box<dyn View>>;
pub struct VStack {
    children: VStackChildren,
    stack_view: Retained<UIStackView>,
    top_padding: f64,
    left_padding: f64,
    bottom_padding: f64,
    right_padding: f64,
}

impl VStack {
    pub fn new(mtm: MainThreadMarker, children: VStackChildren) -> Self {
        let stack_view = UIStackView::new(mtm);

        Self {
            children,
            stack_view,
            top_padding: 0.0,
            left_padding: 0.0,
            bottom_padding: 0.0,
            right_padding: 0.0,
        }
    }

    pub fn with_top_padding(mut self, top_padding: f64) -> Self {
        self.top_padding = top_padding;
        self
    }

    pub fn with_left_padding(mut self, left_padding: f64) -> Self {
        self.left_padding = left_padding;
        self
    }

    pub fn with_bottom_padding(mut self, bottom_padding: f64) -> Self {
        self.bottom_padding = bottom_padding;
        self
    }

    pub fn with_right_padding(mut self, right_padding: f64) -> Self {
        self.right_padding = right_padding;
        self
    }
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
        self.stack_view.setLayoutMargins(UIEdgeInsets {
            top: self.top_padding,
            left: self.left_padding,
            bottom: self.bottom_padding,
            right: self.right_padding,
        });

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
        println!("VStack margins set: top={:.1}, left={:.1}, bottom={:.1}, right={:.1}",
                 self.top_padding, self.left_padding, self.bottom_padding, self.right_padding);

        Box::new(self.stack_view.as_ref())
    }
}
