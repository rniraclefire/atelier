use rbx_dom_weak::types::{CFrame, Color3, Variant, Vector3};

pub trait DataType: Sized {
    fn from_value(value: &r_engine::Value) -> Option<Self>;
    fn into_value(self) -> r_engine::Value;
}

impl DataType for f64 {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::Number(n) => Some(*n),
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::Number(self)
    }
}

impl DataType for bool {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::Bool(self)
    }
}

impl DataType for String {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::String(s) => Some(s.to_str_lossy().to_string()),
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::String(self.as_str().into())
    }
}

impl DataType for Vector3 {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::Vector3(v) => Some(*v),
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::Vector3(self)
    }
}

impl DataType for Color3 {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::Color3(c) => Some(*c),
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::Color3(self)
    }
}

impl DataType for CFrame {
    fn from_value(value: &r_engine::Value) -> Option<Self> {
        match value {
            r_engine::Value::Dom(variant) => match &**variant {
                Variant::CFrame(cf) => Some(*cf),
                _ => None,
            },
            _ => None,
        }
    }

    fn into_value(self) -> r_engine::Value {
        r_engine::Value::Dom(Variant::CFrame(self).into())
    }
}
