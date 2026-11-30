use super::*;
impl App {
    pub(super) fn guide_panel(&mut self) {
        label(
            &self.font,
            "FIELD GUIDE / AVAILABLE AT ANY TIME [F1]",
            250.,
            148.,
        );
        text(
            &self.font,
            "Your absence makes it possible.",
            250.,
            200.,
            27,
            ink(),
        );
        for (i, name) in ["First Signal", "Construction", "Engineering"]
            .into_iter()
            .enumerate()
        {
            if button(
                &self.font,
                name,
                Rect::new(250. + i as f32 * 315., 223., 298., 32.),
                self.design.guide_page == i,
            ) {
                self.design.guide_page = i;
            }
        }
        let sections = match self.design.guide_page {
            1 => [
                (
                    "01 / SELECT A MODULE",
                    "Shift-drag a rectangle around structures. Ctrl+C captures their layout and settings. Stock, energy and live Portal destinations never enter a Blueprint.",
                ),
                (
                    "02 / REUSE THE DESIGN",
                    "Open B, choose a module and Place. Move the preview; R rotates, H/V reflect. A click pays the full cost and builds the whole module, or changes nothing. Escape cancels.",
                ),
                (
                    "03 / KEEP YOUR LIBRARY",
                    "Name, describe and categorize modules in B. Search, duplicate and delete there. Import/export accepts validated JSON. Five examples are available in every new library.",
                ),
                (
                    "04 / EDIT A FACTORY",
                    "R rotates selected outputs. Q copies type and settings. Alt-click replaces compatible belts, Splitters and Storage. Delete removes a selection only if all refunds fit cargo.",
                ),
                (
                    "05 / CROSS WITHOUT COLLISIONS",
                    "Research Logistics. Align a Tunnel entry and exit in the same direction within six tiles. Their finite buffers retain items through saves and demolition. Surface routes can cross.",
                ),
                (
                    "06 / ROUTE DELIBERATELY",
                    "Configure filters, limits and dispatch intervals. Splitters can balance or prefer an output with fallback. Filtered balance keeps materials separated. L shows actual routes and buffer fill.",
                ),
            ],
            2 => [
                (
                    "01 / BUILD AN INDEPENDENT GRID",
                    "Research Power. Place Poles within six Manhattan tiles of each other, with sources and consumers within three. Open N and enable local grids for the observed world. K shows wiring.",
                ),
                (
                    "02 / STORE REAL SURPLUS",
                    "Batteries store 1,000 energy and transfer at most 10 per tick. Default charging uses spare Solar power. Configure fuel charging if needed; disable a Switch to split grids.",
                ),
                (
                    "03 / FIND THE CONSTRAINT",
                    "Open P for resource flows and bounded history. Select a machine for input deficits, output stock, power and utilization. J jumps to a bottleneck. Observed means frozen, not broken.",
                ),
                (
                    "04 / CHOOSE A SPECIALIZATION",
                    "Foundry favors smelting. Precision opens Cryosphere's crystal-efficient Circuits. Fracture Research opens fast Portals and an energy-intensive Circuit recipe. Compare local conditions before building.",
                ),
                (
                    "05 / VERIFY YOUR ENGINEERING",
                    "After First Signal, C offers optional throughput, energy, reliability, compactness and multi-source logistics trials. They measure real active ticks. There are no deadlines or daily tasks.",
                ),
                (
                    "06 / EXPERIMENT SAFELY",
                    "F6 opens the isolated Lab. Use test Sources and Sinks, run 10/100/1,000 ticks or until blocked, and compare A/B results. Only Blueprint library changes return to the campaign.",
                ),
            ],
            _ => [
                (
                    "01 / POWER",
                    "Build a Generator and load Carbon. Each Carbon supplies 2,000 energy, at up to 20 power per tick on the starter bus. Solar offers a fuel-free alternative after Electronics.",
                ),
                (
                    "02 / MATERIAL FLOW",
                    "Place an Extractor on Ferrite, facing a Conveyor, Furnace and Storage. Inputs accept adjacent deliveries. Outputs follow the white dot. Hand extraction and Alloy crafting can repair an early mistake.",
                ),
                (
                    "03 / OBSERVATION",
                    "The world you observe is frozen. Switch cards or Tab to let it work. U releases observation and shows passive telemetry. Menus, pause and quitting stop the universe.",
                ),
                (
                    "04 / ELECTRONICS",
                    "Produce 5 Alloy in Furnaces. Research Electronics with cargo materials. Configure an Assembler for Circuits, load Conductors and Silicate, then produce 4 Circuits for Interconnection.",
                ),
                (
                    "05 / LINK FACTORIES",
                    "Build a Portal in each world. Select the sender, Link, then feed its input. Received goods leave through the destination arrow. Delivery waits while the destination is observed.",
                ),
                (
                    "06 / FIRST SIGNAL",
                    "Produce 5 Alloy in each starting world and deliver 20 items by Portal. Then explore independent research paths and optional engineering goals. Seed conditions and factory designs change the route.",
                ),
            ],
        };
        for (i, (title, body)) in sections.into_iter().enumerate() {
            let x = 250. + (i % 2) as f32 * 474.;
            let y = 291. + (i / 2) as f32 * 133.;
            text(&self.font, title, x, y, 12, accent());
            wrapped(&self.font, body, x, y + 25., 444., 12, muted());
        }
        line(250., 674., 920.);
        wrapped(
            &self.font,
            "F2 catalog / favorites | B Blueprints | P statistics | N power | C commissions | F4 events | F6 Lab | T research | F5 save | F9 load | Escape menu",
            250.,
            704.,
            920.,
            11,
            ink(),
        );
    }
}
