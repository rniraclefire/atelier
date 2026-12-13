use crate::{
    compound::Compound,
    number::{Narrow as _, Numbers},
};
use rbx_dom_weak::types::{UDim, UDim2};

impl Compound for UDim2 {
    fn format(&self) -> String {
        format!("{{{}}}, {{{}}}", self.x.format(), self.y.format())
    }

    fn parse(&self, text: &str) -> Option<Self> {
        let numbers = Numbers::parse(text)?;
        let &[x_scale, x_offset, y_scale, y_offset] = numbers.as_slice() else {
            return None;
        };

        Some(Self::new(
            UDim::new(x_scale.to_f32(), x_offset.to_i32()),
            UDim::new(y_scale.to_f32(), y_offset.to_i32()),
        ))
    }

    fn components(&self) -> Vec<(&'static str, r_engine::Value)> {
        vec![
            ("X", r_engine::Value::UDim(self.x)),
            ("Y", r_engine::Value::UDim(self.y)),
        ]
    }

    fn set_component(&mut self, index: usize, component: &r_engine::Value) {
        let r_engine::Value::UDim(udim) = component else {
            return;
        };

        match index {
            0 => self.x = *udim,
            1 => self.y = *udim,
            _ => {}
        }
    }
}
