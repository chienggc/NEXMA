use mobileflow_core::UiSnapshot;

pub struct Inspector;

impl Inspector {
    pub fn new() -> Self {
        Self
    }

    pub fn print_hierarchy(snapshot: &UiSnapshot) {
        Self::print_element(&snapshot.root, 0);
    }

    fn print_element(element: &mobileflow_core::UiElement, depth: usize) {
        let indent = "  ".repeat(depth);
        let role = element.role.as_deref().unwrap_or("unknown");
        let text = element.text.as_deref().unwrap_or("");
        let test_id = element
            .test_id
            .as_ref()
            .map(|id| format!(" [testId={}]", id))
            .unwrap_or_default();

        println!(
            "{}{}{} \"{}\" visible={} enabled={}",
            indent, role, test_id, text, element.visible, element.enabled
        );

        for child in &element.children {
            Self::print_element(child, depth + 1);
        }
    }

    pub fn suggest_locator(element: &mobileflow_core::UiElement) -> String {
        if let Some(test_id) = &element.test_id {
            return format!("device.getByTestId(\"{}\")", test_id);
        }
        if let Some(label) = &element.label {
            if let Some(role) = &element.role {
                return format!(
                    "device.getByRole(\"{}\", {{ name: \"{}\" }})",
                    role, label
                );
            }
            return format!("device.getByLabel(\"{}\")", label);
        }
        if let Some(text) = &element.text {
            return format!("device.getByText(\"{}\")", text);
        }
        "// No reliable locator available".to_string()
    }
}

impl Default for Inspector {
    fn default() -> Self {
        Self::new()
    }
}
