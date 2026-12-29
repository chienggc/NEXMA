use nexma_core::{ElementRef, NEXMAError, UiElement, UiSnapshot};
use nexma_device::DeviceAdapter;
use std::io::{self, BufRead, Write as _};

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const CYAN: &str = "\x1b[36m";
const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const MAGENTA: &str = "\x1b[35m";

pub struct Inspector<'a> {
    adapter: &'a mut dyn DeviceAdapter,
    snapshot: Option<UiSnapshot>,
    search_results: Vec<FlatElement>,
}

#[derive(Clone)]
struct FlatElement {
    element: UiElement,
    depth: usize,
    path: String,
}

impl<'a> Inspector<'a> {
    pub fn new(adapter: &'a mut dyn DeviceAdapter) -> Self {
        Self {
            adapter,
            snapshot: None,
            search_results: Vec::new(),
        }
    }

    pub async fn run(&mut self) -> Result<(), NEXMAError> {
        println!("{}{}NEXMA Inspector{}", BOLD, CYAN, RESET);
        println!("{}Type 'help' for available commands.{}\n", DIM, RESET);

        self.refresh().await?;

        let stdin = io::stdin();
        loop {
            print!("{}inspect>{} ", CYAN, RESET);
            io::stdout().flush().ok();

            let mut line = String::new();
            if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
                break;
            }
            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            let parts: Vec<&str> = line.splitn(3, ' ').collect();
            let cmd = parts[0];

            match cmd {
                "quit" | "exit" | "q" => break,
                "help" | "h" => Self::print_help(),
                "tree" | "t" => {
                    let max_depth = if parts.len() >= 3 && parts[1] == "--depth" {
                        parts[2].parse::<usize>().ok()
                    } else {
                        None
                    };
                    self.cmd_tree(max_depth);
                }
                "find" | "f" => {
                    if parts.len() < 2 {
                        println!("{}Usage: find <text>{}", YELLOW, RESET);
                    } else {
                        let query = &line[cmd.len()..].trim();
                        self.cmd_find(query);
                    }
                }
                "select" | "s" => {
                    if parts.len() < 2 {
                        println!("{}Usage: select <index>{}", YELLOW, RESET);
                    } else if let Ok(idx) = parts[1].parse::<usize>() {
                        self.cmd_select(idx);
                    } else {
                        println!("{}Invalid index{}", YELLOW, RESET);
                    }
                }
                "tap" => {
                    if parts.len() < 2 {
                        println!("{}Usage: tap <index>{}", YELLOW, RESET);
                    } else if let Ok(idx) = parts[1].parse::<usize>() {
                        self.cmd_tap(idx).await;
                    } else {
                        println!("{}Invalid index{}", YELLOW, RESET);
                    }
                }
                "fill" => {
                    if parts.len() < 3 {
                        println!("{}Usage: fill <index> <text>{}", YELLOW, RESET);
                    } else if let Ok(idx) = parts[1].parse::<usize>() {
                        let text = parts[2];
                        self.cmd_fill(idx, text).await;
                    } else {
                        println!("{}Invalid index{}", YELLOW, RESET);
                    }
                }
                "screenshot" | "ss" => {
                    self.cmd_screenshot().await;
                }
                "refresh" | "r" => {
                    if let Err(e) = self.refresh().await {
                        println!("{}Error refreshing: {}{}", YELLOW, e, RESET);
                    } else {
                        println!("{}Hierarchy refreshed.{}", GREEN, RESET);
                    }
                }
                "locator" | "l" => {
                    if parts.len() < 2 {
                        println!("{}Usage: locator <index>{}", YELLOW, RESET);
                    } else if let Ok(idx) = parts[1].parse::<usize>() {
                        self.cmd_locator(idx);
                    } else {
                        println!("{}Invalid index{}", YELLOW, RESET);
                    }
                }
                _ => {
                    println!("{}Unknown command: '{}'. Type 'help' for options.{}", YELLOW, cmd, RESET);
                }
            }
            println!();
        }

        println!("Inspector closed.");
        Ok(())
    }

    async fn refresh(&mut self) -> Result<(), NEXMAError> {
        self.snapshot = Some(self.adapter.get_hierarchy().await?);
        self.search_results.clear();
        Ok(())
    }

    fn print_help() {
        println!("{}{}Commands:{}", BOLD, CYAN, RESET);
        println!("  {}tree{}              Print the full UI hierarchy", GREEN, RESET);
        println!("  {}tree --depth N{}    Print hierarchy up to depth N", GREEN, RESET);
        println!("  {}find <text>{}       Search elements by text, ID, or label", GREEN, RESET);
        println!("  {}select <index>{}    Show details and locator for a search result", GREEN, RESET);
        println!("  {}tap <index>{}       Tap a search result element", GREEN, RESET);
        println!("  {}fill <index> <text>{} Fill text into an element", GREEN, RESET);
        println!("  {}screenshot{}        Capture and save a screenshot", GREEN, RESET);
        println!("  {}refresh{}           Refresh the UI hierarchy from device", GREEN, RESET);
        println!("  {}locator <index>{}   Generate TypeScript locator code", GREEN, RESET);
        println!("  {}help{}              Show this help", GREEN, RESET);
        println!("  {}quit{}              Exit the inspector", GREEN, RESET);
    }

    fn cmd_tree(&self, max_depth: Option<usize>) {
        let Some(snapshot) = &self.snapshot else {
            println!("{}No hierarchy loaded. Run 'refresh' first.{}", YELLOW, RESET);
            return;
        };
        println!("{}{}UI Hierarchy{} ({})", BOLD, CYAN, RESET, snapshot.timestamp.format("%H:%M:%S"));
        print_tree_element(&snapshot.root, "", true, 0, max_depth, None);
    }

    fn cmd_find(&mut self, query: &str) {
        let Some(snapshot) = &self.snapshot else {
            println!("{}No hierarchy loaded. Run 'refresh' first.{}", YELLOW, RESET);
            return;
        };
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();
        flatten_tree(&snapshot.root, 0, "root", &mut results);

        self.search_results = results
            .into_iter()
            .filter(|fe| {
                let el = &fe.element;
                matches_query(el, &query_lower)
            })
            .collect();

        if self.search_results.is_empty() {
            println!("{}No elements found matching '{}'.{}", YELLOW, query, RESET);
            return;
        }

        println!(
            "{}Found {} element(s) matching '{}':{}\n",
            GREEN,
            self.search_results.len(),
            query,
            RESET
        );

        for (i, fe) in self.search_results.iter().enumerate() {
            let el = &fe.element;
            let role_str = el.role.as_deref().unwrap_or("?");
            let text_str = el.text.as_deref().unwrap_or("");
            let vis = if el.visible && el.enabled {
                format!("{}\u{25cf}{}", GREEN, RESET)
            } else if el.visible {
                format!("{}\u{25cf}{}", YELLOW, RESET)
            } else {
                format!("{}\u{25cb}{}", DIM, RESET)
            };
            let id_str = el
                .test_id
                .as_ref()
                .map(|id| format!(" {}id={}{}", DIM, id, RESET))
                .unwrap_or_default();
            println!(
                "  {}[{}]{} {} [{}] \"{}\"{}",
                CYAN, i, RESET, vis, role_str, text_str, id_str
            );
        }
    }

    fn cmd_select(&self, idx: usize) {
        let Some(fe) = self.search_results.get(idx) else {
            println!("{}Index {} out of range (0–{}).{}", YELLOW, idx, self.search_results.len().saturating_sub(1), RESET);
            return;
        };
        print_element_details(&fe.element, &fe.path);
        println!("\n{}{}Suggested locators:{}", BOLD, MAGENTA, RESET);
        for loc in suggest_locators(&fe.element) {
            println!("  {}{}{}", CYAN, loc, RESET);
        }
    }

    async fn cmd_tap(&mut self, idx: usize) {
        let Some(fe) = self.search_results.get(idx) else {
            println!("{}Index {} out of range.{}", YELLOW, idx, RESET);
            return;
        };
        let el = &fe.element;
        let element_ref = ui_element_to_ref(el);
        match self.adapter.tap(&element_ref).await {
            Ok(()) => println!("{}Tapped element [{}].{}", GREEN, idx, RESET),
            Err(e) => println!("{}Tap failed: {}{}", YELLOW, e, RESET),
        }
    }

    async fn cmd_fill(&mut self, idx: usize, text: &str) {
        let Some(fe) = self.search_results.get(idx) else {
            println!("{}Index {} out of range.{}", YELLOW, idx, RESET);
            return;
        };
        let element_ref = ui_element_to_ref(&fe.element);
        match self.adapter.input_text(&element_ref, text).await {
            Ok(()) => println!("{}Filled element [{}] with '{}'.{}", GREEN, idx, text, RESET),
            Err(e) => println!("{}Fill failed: {}{}", YELLOW, e, RESET),
        }
    }

    async fn cmd_screenshot(&mut self) {
        match self.adapter.screenshot().await {
            Ok(data) => {
                let path = format!("screenshot_{}.png", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
                match std::fs::write(&path, &data) {
                    Ok(()) => println!("{}Screenshot saved: {} ({} bytes){}", GREEN, path, data.len(), RESET),
                    Err(e) => println!("{}Failed to write file: {}{}", YELLOW, e, RESET),
                }
            }
            Err(e) => println!("{}Screenshot failed: {}{}", YELLOW, e, RESET),
        }
    }

    fn cmd_locator(&self, idx: usize) {
        let Some(fe) = self.search_results.get(idx) else {
            println!("{}Index {} out of range.{}", YELLOW, idx, RESET);
            return;
        };
        let locators = suggest_locators(&fe.element);
        if locators.is_empty() {
            println!("{}No reliable locator available for this element.{}", YELLOW, RESET);
            return;
        }
        println!("{}{}TypeScript locator code:{}", BOLD, MAGENTA, RESET);
        println!();
        for (i, loc) in locators.iter().enumerate() {
            let marker = if i == 0 { format!("{} (best)", GREEN) } else { DIM.to_string() };
            println!("  {}await {}.tap();{}", marker, loc, RESET);
        }
    }
}

fn print_tree_element(
    el: &UiElement,
    prefix: &str,
    is_last: bool,
    depth: usize,
    max_depth: Option<usize>,
    highlight_id: Option<&str>,
) {
    if let Some(max) = max_depth {
        if depth > max {
            return;
        }
    }

    let connector = if depth == 0 { "" } else if is_last { "└── " } else { "├── " };
    let role = el.role.as_deref().unwrap_or("View");
    let text_part = el
        .text
        .as_ref()
        .map(|t| format!(" \"{}\"", truncate(t, 40)))
        .unwrap_or_default();
    let id_part = el
        .test_id
        .as_ref()
        .map(|id| format!(" {}(id: {}){}", DIM, id, RESET))
        .unwrap_or_default();
    let placeholder_part = el
        .placeholder
        .as_ref()
        .map(|p| format!(" {}placeholder: \"{}\"{}", DIM, p, RESET))
        .unwrap_or_default();

    let is_highlight = highlight_id.is_some_and(|hid| el.id.as_deref() == Some(hid));

    let color = if is_highlight {
        CYAN
    } else if el.visible && el.enabled {
        GREEN
    } else if el.visible {
        YELLOW
    } else {
        DIM
    };

    println!(
        "{}{}{}[{}]{}{}{}{}",
        prefix, connector, color, role, text_part, RESET, id_part, placeholder_part
    );

    let child_prefix = if depth == 0 {
        String::new()
    } else {
        format!("{}{}", prefix, if is_last { "    " } else { "│   " })
    };

    let count = el.children.len();
    for (i, child) in el.children.iter().enumerate() {
        print_tree_element(child, &child_prefix, i == count - 1, depth + 1, max_depth, highlight_id);
    }
}

fn print_element_details(el: &UiElement, path: &str) {
    println!("{}{}Element details:{}", BOLD, CYAN, RESET);
    println!("  Path:        {}{}{}", DIM, path, RESET);
    if let Some(role) = &el.role {
        println!("  Role:        {}", role);
    }
    if let Some(text) = &el.text {
        println!("  Text:        \"{}\"", text);
    }
    if let Some(label) = &el.label {
        println!("  Label:       \"{}\"", label);
    }
    if let Some(test_id) = &el.test_id {
        println!("  Test ID:     {}{}{}", CYAN, test_id, RESET);
    }
    if let Some(placeholder) = &el.placeholder {
        println!("  Placeholder: \"{}\"", placeholder);
    }
    if let Some(bounds) = &el.bounds {
        println!(
            "  Bounds:      x={} y={} w={} h={}",
            bounds.x, bounds.y, bounds.width, bounds.height
        );
    }
    let vis_color = if el.visible { GREEN } else { DIM };
    let en_color = if el.enabled { GREEN } else { YELLOW };
    println!(
        "  Visible:     {}{}{}  Enabled: {}{}{}",
        vis_color, el.visible, RESET, en_color, el.enabled, RESET
    );
    println!("  Children:    {}", el.children.len());
}

pub fn suggest_locators(el: &UiElement) -> Vec<String> {
    let mut locators = Vec::new();

    if let Some(test_id) = &el.test_id {
        locators.push(format!("device.getByTestId(\"{}\")", test_id));
    }
    if let Some(label) = &el.label {
        locators.push(format!("device.getByLabel(\"{}\")", label));
    }
    if let Some(role) = &el.role {
        if let Some(text) = el.text.as_ref().or(el.label.as_ref()) {
            locators.push(format!(
                "device.getByRole(\"{}\", {{ name: \"{}\" }})",
                role, text
            ));
        }
    }
    if let Some(text) = &el.text {
        locators.push(format!("device.getByText(\"{}\")", text));
    }
    if let Some(placeholder) = &el.placeholder {
        locators.push(format!("device.getByPlaceholder(\"{}\")", placeholder));
    }

    locators
}

fn flatten_tree(el: &UiElement, depth: usize, path: &str, out: &mut Vec<FlatElement>) {
    out.push(FlatElement {
        element: el.clone(),
        depth,
        path: path.to_string(),
    });
    for (i, child) in el.children.iter().enumerate() {
        let child_role = child.role.as_deref().unwrap_or("View");
        let child_path = format!("{} > {}[{}]", path, child_role, i);
        flatten_tree(child, depth + 1, &child_path, out);
    }
}

fn matches_query(el: &UiElement, query: &str) -> bool {
    if let Some(text) = &el.text {
        if text.to_lowercase().contains(query) {
            return true;
        }
    }
    if let Some(label) = &el.label {
        if label.to_lowercase().contains(query) {
            return true;
        }
    }
    if let Some(test_id) = &el.test_id {
        if test_id.to_lowercase().contains(query) {
            return true;
        }
    }
    if let Some(id) = &el.id {
        if id.to_lowercase().contains(query) {
            return true;
        }
    }
    if let Some(placeholder) = &el.placeholder {
        if placeholder.to_lowercase().contains(query) {
            return true;
        }
    }
    if let Some(role) = &el.role {
        if role.to_lowercase().contains(query) {
            return true;
        }
    }
    false
}

fn ui_element_to_ref(el: &UiElement) -> ElementRef {
    ElementRef {
        element_id: el.id.clone().unwrap_or_default(),
        session_id: String::new(),
        bounds: el.bounds,
        text: el.text.clone(),
        label: el.label.clone(),
        role: el.role.clone(),
        enabled: el.enabled,
        visible: el.visible,
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max - 1])
    }
}
