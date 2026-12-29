fn main() {
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set("CompanyName", "SpaceCorps Technology AB")
        .set("ProductName", "Open Search CRM")
        .set(
            "FileDescription",
            "Open Search CRM - search visibility and SEO action plans",
        )
        .set("OriginalFilename", "open-search-crm.exe")
        .compile()
        .expect("Windows resource compiler");
}
