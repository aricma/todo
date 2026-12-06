pub fn split_path(path: &str) -> (String, String) {
    path.rfind('/').map_or_else(
        || (String::new(), path.to_owned()),
        |at| (path[..=at].to_owned(), path[at + 1..].to_owned()),
    )
}
