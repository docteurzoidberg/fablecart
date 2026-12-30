//! Where the files of the console are: beside this program in an archive, or in the prototypes where they were built.

use std::path::{Path, PathBuf};

pub struct Places {
    /// Makes the cartridges.
    pub cart: PathBuf,
    /// Plays without a window.
    pub headless: PathBuf,
    pub tsc: PathBuf,
    /// The script engine inside the games in TypeScript, and the program that hides their source.
    pub runtime: PathBuf,
    pub compiler: PathBuf,
    /// The folder of cart-sdk.d.ts.
    pub sdk: PathBuf,
    pub rust_sdk: PathBuf,
    pub rust_voxel: PathBuf,
    pub libraries: PathBuf,
    pub templates: PathBuf,
    /// The page that plays a game, and the core that it loads.
    pub page: PathBuf,
    pub core: PathBuf,
}

impl Places {
    /// The same folders for every system: tools/build_archive.py fills them.
    fn archive(root: &Path) -> Self {
        let tool = |name: &str| root.join("tools").join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        Self {
            cart: tool("cart"),
            headless: tool("headless"),
            tsc: root.join("tools/typescript/lib").join(format!("tsc{}", std::env::consts::EXE_SUFFIX)),
            runtime: root.join("engine/runtime.wasm"),
            compiler: root.join("engine/compiler.wasm"),
            sdk: root.join("sdk/typescript"),
            rust_sdk: root.join("sdk/rust/lib.rs"),
            rust_voxel: root.join("sdk/rust/voxel.rs"),
            libraries: root.join("libraries"),
            templates: root.join("templates"),
            page: root.join("player"),
            core: root.join("player/console_core.wasm"),
        }
    }

    fn prototypes(root: &Path) -> Self {
        let (typescript, p2, voxel) = (root.join("p3-typescript"), root.join("p2-abi"), root.join("p6-voxel"));
        Self {
            cart: typescript.join("cli/target/release/cart"),
            headless: p2.join("target/release/headless"),
            tsc: typescript.join("vendor/typescript/lib/tsc"),
            runtime: typescript.join("build/runtime.wasm"),
            compiler: typescript.join("build/compiler.wasm"),
            sdk: typescript.join("sdk"),
            rust_sdk: p2.join("cart-sdk/src/lib.rs"),
            rust_voxel: voxel.join("game-rust/src/voxel.rs"),
            libraries: voxel.join("build/libraries"),
            templates: root.join("p8-agent/templates"),
            page: p2.join("web"),
            core: p2.join("target/wasm32-unknown-unknown/release/console_core.wasm"),
        }
    }

    /// No path is known when this program is compiled: it would tell the folders of whoever built it, and stop working when it moves.
    pub fn find() -> Result<Self, String> {
        // A link to this program, in a folder of commands, leads to the real one.
        let program = std::env::current_exe().and_then(|p| p.canonicalize()).map_err(|e| format!("cannot find where the console is: {e}"))?;
        Self::around(&program)
    }

    fn around(program: &Path) -> Result<Self, String> {
        let folder = program.parent().unwrap_or(program);
        if folder.join("engine").is_dir() {
            return Ok(Self::archive(folder));
        }
        let prototypes = program.ancestors().find(|f| f.join("p8-agent/templates").is_dir());
        prototypes.map(Self::prototypes).ok_or_else(|| format!("the files of the console are not beside {}: keep its folder whole, or decompress the archive again", program.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_are_beside_the_program_or_in_the_prototypes() {
        let root = std::env::temp_dir().join(format!("fablecart-places-{}", std::process::id()));
        let (archive, built) = (root.join("fablecart"), root.join("prototypes/p8-agent/tool/target/release"));
        for folder in [archive.join("engine"), built.clone(), root.join("prototypes/p8-agent/templates"), root.join("alone")] {
            std::fs::create_dir_all(folder).unwrap();
        }
        assert_eq!(Places::around(&archive.join("console")).unwrap().runtime, archive.join("engine/runtime.wasm"));
        assert_eq!(Places::around(&built.join("console")).unwrap().page, root.join("prototypes/p2-abi/web"));
        assert!(Places::around(&root.join("alone/console")).is_err_and(|e| e.contains("decompress the archive again")));
        std::fs::remove_dir_all(root).unwrap();
    }
}
