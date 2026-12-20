use egui::*;

pub struct AnchoredPopup {
    id: Id,
    align: RectAlign,
}

impl AnchoredPopup {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            align: RectAlign::BOTTOM_END,
        }
    }

    pub fn align(mut self, align: RectAlign) -> Self {
        self.align = align;
        self
    }

    pub fn close(&self, ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(self.open_id(), false));
    }

    pub fn show<R>(
        self,
        anchor: &Response,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<InnerResponse<R>> {
        let ctx = &anchor.ctx;
        let open_id = self.open_id();
        let mut open = ctx.data(|data| data.get_temp(open_id)).unwrap_or(false);
        if anchor.clicked() {
            open = !open;
        }
        let child_open = Popup::is_any_open(ctx);

        let popup = Popup::from_response(anchor)
            .open_bool(&mut open)
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .align(self.align)
            .show(add_contents);

        if let Some(popup) = &popup
            && popup.response.clicked_elsewhere()
            && !child_open
            && !anchor.clicked()
        {
            open = false;
        }

        ctx.data_mut(|data| data.insert_temp(open_id, open));
        popup
    }

    fn open_id(&self) -> Id {
        self.id.with("open")
    }
}
