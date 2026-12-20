use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Rect, Size},
    widgets::{Clear, Widget},
};

use crate::{
    Context,
    compositor::{ComponentPosition, Compositor},
};

impl Compositor {
    pub fn render(&self, buffer: &mut Buffer, ctx: &mut Context) {
        let mut area = Rect {
            width: self.size.width,
            height: self.size.height,
            ..Default::default()
        };

        let topbar = |area: &mut Rect| {
            area.y = 1;
            area.height = area.height.saturating_sub(1);
            Rect::new(area.x, 0, area.width, 1)
        };
        let bottombar = |area: &mut Rect| {
            area.height = area.height.saturating_sub(1);
            Rect::new(area.x, area.height + 1, area.width, 1)
        };
        let leftpanel = |area: &mut Rect| {
            let r = (area.width as f32 * 0.25).round() as u16;
            area.width -= r;
            area.x = r;
            Rect::new(0, area.y, r, area.height)
        };
        let rightpanel = |area: &mut Rect| {
            let r = (self.size.width as f32 * 0.2).round() as u16;
            area.width -= r;
            Rect::new(area.width - r, area.y, r, area.height)
        };

        let floating =
            |area: &Rect| area.centered(Constraint::Percentage(75), Constraint::Percentage(80));

        if self.components.is_empty() {
            self.render_main(area, buffer, ctx);
        }

        for (i, (pos, comp)) in self.components.iter().enumerate() {
            let comp_area = match pos {
                ComponentPosition::TopBar => topbar(&mut area),
                ComponentPosition::BottomBar => bottombar(&mut area),
                ComponentPosition::Leftpanel => leftpanel(&mut area),
                ComponentPosition::Rightpanel => rightpanel(&mut area),
                ComponentPosition::Floating => floating(&area),
                _ => unreachable!(),
            };

            if i + 1 == self.components.len() {
                self.render_main(area, buffer, ctx);
            }

            if pos == &ComponentPosition::Floating && comp.is_visible(ctx) {
                Clear.render(comp_area, buffer);
            }

            if comp.is_visible(ctx) && comp.redraw(ctx) {
                comp.render(comp_area, buffer, ctx);
            }
        }
    }

    fn render_main(&self, area: Rect, buffer: &mut Buffer, ctx: &mut Context) {
        if let Some(main) = self.main_components.first()
            && main.redraw(ctx)
        {
            main.render(area, buffer, ctx);
        }
    }
}
