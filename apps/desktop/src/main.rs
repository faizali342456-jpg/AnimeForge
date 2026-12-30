use forge_core::AnimeForgeProject;

fn main() {
    let project = AnimeForgeProject::new("Untitled AnimeForge Project");
    println!("AnimeForge project core initialized: {}", project.name);
    println!("The desktop interface is the next milestone.");
}
