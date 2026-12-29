use mobileflow_core::{ElementRef, LocatorStrategy, MobileFlowError, UiElement, UiSnapshot};

pub struct LocatorResolver;

impl LocatorResolver {
    pub fn resolve(
        snapshot: &UiSnapshot,
        locator: &LocatorStrategy,
    ) -> Result<ElementRef, MobileFlowError> {
        let matches = Self::find_matches(&snapshot.root, locator);

        match matches.len() {
            0 => Err(MobileFlowError::ElementNotFound(format!("{:?}", locator))),
            1 => Ok(matches.into_iter().next().unwrap()),
            n => Err(MobileFlowError::AmbiguousLocator(
                format!("{:?}", locator),
                n,
            )),
        }
    }

    pub fn resolve_all(
        snapshot: &UiSnapshot,
        locator: &LocatorStrategy,
    ) -> Vec<ElementRef> {
        Self::find_matches(&snapshot.root, locator)
    }

    fn find_matches(element: &UiElement, locator: &LocatorStrategy) -> Vec<ElementRef> {
        let mut results = Vec::new();

        if Self::matches_element(element, locator) {
            results.push(Self::to_element_ref(element));
        }

        for child in &element.children {
            results.extend(Self::find_matches(child, locator));
        }

        results
    }

    fn matches_element(element: &UiElement, locator: &LocatorStrategy) -> bool {
        match locator {
            LocatorStrategy::TestId(id) => {
                element.test_id.as_deref() == Some(id.as_str())
            }
            LocatorStrategy::AccessibilityLabel(label) => {
                element.label.as_deref() == Some(label.as_str())
            }
            LocatorStrategy::Role { role, name } => {
                let role_match = element.role.as_deref() == Some(role.as_str());
                let name_match = match name {
                    Some(n) => element.label.as_deref() == Some(n.as_str())
                        || element.text.as_deref() == Some(n.as_str()),
                    None => true,
                };
                role_match && name_match
            }
            LocatorStrategy::Text(text) => {
                element.text.as_deref() == Some(text.as_str())
            }
            LocatorStrategy::Placeholder(ph) => {
                element.placeholder.as_deref() == Some(ph.as_str())
            }
            LocatorStrategy::XPath(_) => {
                // XPath resolution is a future enhancement
                false
            }
        }
    }

    fn to_element_ref(element: &UiElement) -> ElementRef {
        ElementRef {
            element_id: element.id.clone().unwrap_or_default(),
            session_id: String::new(),
            bounds: element.bounds,
            text: element.text.clone(),
            label: element.label.clone(),
            role: element.role.clone(),
            enabled: element.enabled,
            visible: element.visible,
        }
    }
}
