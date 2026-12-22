#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    pub body: String,
}

pub fn route(req: &Request) -> Response {
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => Response {
            status: 200,
            body: "{\"status\":\"ok\"}".to_string(),
        },
        ("GET", "/version") => Response {
            status: 200,
            body: "{\"version\":\"0.1.0\"}".to_string(),
        },
        _ => Response {
            status: 404,
            body: "{\"error\":\"not_found\"}".to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_returns_200() {
        let req = Request {
            method: "GET".to_string(),
            path: "/health".to_string(),
        };
        let res = route(&req);
        assert_eq!(res.status, 200);
        assert!(res.body.contains("ok"));
    }

    #[test]
    fn unknown_path_returns_404() {
        let req = Request {
            method: "GET".to_string(),
            path: "/missing".to_string(),
        };
        assert_eq!(route(&req).status, 404);
    }
}
