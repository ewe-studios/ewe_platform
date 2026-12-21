//! Drive the mounted desktop by its visible controls.
use crate::collapsible::protocol::*;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

pub(in crate::collapsible) struct Desktop(HeadlessDesktop);

impl Desktop {
    pub(in crate::collapsible) async fn open(server: bool) -> Result<Self, String> {
        let (view, core) = crate::catalog(server).await;
        let mut host = HeadlessDesktop::open_with_launch_and_platform_text(
            view,
            Some(core),
            size(px(1141.), px(1399.)),
            crate::native_theme().map_err(|e| format!("Read theme {e:?}"))?,
            &crate::launch_assets(),
            !server,
        );
        host.set_reduce_motion(true);
        host.redraw();
        Ok(Self(host))
    }
    fn settle(&mut self) -> Result<(), String> {
        self.0.redraw();
        self.0.surface_error().map_or(Ok(()), Err)
    }
    fn click(&mut self, id: &str) -> Result<(), String> {
        let center = self
            .0
            .named_bounds(id)
            .ok_or_else(|| format!("Locate {id}"))?
            .center();
        self.0.pointer_press(center);
        self.0.pointer_release(center);
        self.settle()
    }
    fn search(&mut self) -> Result<(), String> {
        self.click("catalog-components")?;
        let area = self
            .0
            .named_bounds("component-results-scroll")
            .ok_or("Find results")?;
        let card = self
            .0
            .named_bounds("Collapsible")
            .ok_or("Find Collapsible")?;
        if !area.contains(&card.center()) {
            self.0.scroll_to_offset(
                "component-results-scroll",
                area.center().y - card.center().y,
            );
            self.settle()?;
        }
        if !self
            .0
            .named_bounds("Collapsible")
            .is_some_and(|bounds| area.contains(&bounds.center()))
        {
            return Err("The card is outside the list".into());
        }
        Ok(())
    }
}

mod evidence;
fn target(choice: Choice) -> &'static str {
    match choice {
        Choice::Order => "collapsible-order",
        Choice::Question => "collapsible-question",
        Choice::QuestionArrow => "collapsible-faq-icon",
        Choice::Usage => "collapsible-toggle-usage",
        Choice::Billing => "collapsible-billing",
        Choice::Settings => "collapsible-settings",
        Choice::Push => "collapsible-push",
        Choice::Email => "collapsible-email",
        Choice::Sms => "collapsible-sms",
        Choice::Keys => "collapsible-api-keys",
        Choice::Add => "collapsible-add-key",
        Choice::Production => "collapsible-production-more",
        Choice::Development => "collapsible-development-more",
        Choice::Staging => "collapsible-staging-more",
        Choice::Components => "collapsible-components",
        Choice::Ui => "collapsible-ui",
        Choice::Profile => "collapsible-profile",
        Choice::Theme => "catalog-theme",
    }
}

impl Desktop {
    fn reach(&mut self, name: &str) -> Result<(), String> {
        let area = self
            .0
            .named_bounds("panel-detail-scroll")
            .ok_or("Find the detail viewport")?;
        let button = self
            .0
            .named_bounds(name)
            .ok_or_else(|| format!("Find {name}"))?;
        if !area.contains(&button.center()) {
            self.0.scroll_event(gpui::ScrollEvent {
                position: area.center(),
                delta: gpui::ScrollDelta::Pixels(gpui::point(
                    px(0.),
                    area.center().y - button.center().y,
                )),
                source: gpui::ScrollSource::Pointer,
                touch_phase: gpui::TouchPhase::Moved,
                modifiers: gpui::Modifiers::default(),
            });
            self.settle()?;
        }
        if !self
            .0
            .named_bounds(name)
            .is_some_and(|b| area.contains(&b.center()))
        {
            return Err(format!("Could not reveal {name} in {area:?}"));
        }
        Ok(())
    }
}
impl Gallery for Desktop {
    fn find_collapsible(&mut self) -> Result<(), String> {
        self.search()
    }
    fn show_collapsible(&mut self) -> Result<(), String> {
        self.click("Collapsible")
    }
    fn choose(&mut self, choice: Choice) -> Result<(), String> {
        let id = target(choice);
        if !matches!(choice, Choice::Theme) {
            self.reach(id)?;
        }
        self.click(id)
    }
    fn try_activation(&mut self, choice: Choice) -> bool {
        self.0.enter_named(target(choice))
    }
    fn read_gallery(&mut self) -> Result<Page, String> {
        self.read_page()
    }
    fn sweep_tree(&mut self) -> Result<Vec<Hover>, String> {
        self.hover_examples()
    }
}
