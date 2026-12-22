#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Endpoint {
    pub service: String,
    pub url: String,
}

pub fn resolve_endpoint<'a>(endpoints: &'a [Endpoint], name: &str) -> Option<&'a Endpoint> {
    endpoints.iter().find(|e| e.service == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_service() {
        let eps = vec![Endpoint {
            service: "billing".to_string(),
            url: "http://127.0.0.1:9001".to_string(),
        }];
        assert_eq!(
            resolve_endpoint(&eps, "billing").map(|e| e.url.as_str()),
            Some("http://127.0.0.1:9001")
        );
    }
}
