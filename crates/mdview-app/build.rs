//! Embed the application icon and version metadata into the Windows executable.

fn main() {
    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("../../assets/icons/mdview.ico");
        resource.set("ProductName", "MD View");
        resource.set("FileDescription", "MD View — Native Markdown, text, and code editor");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=could not embed Windows resources: {error}");
        }
    }
    println!("cargo:rerun-if-changed=../../assets/icons/mdview.ico");
}
