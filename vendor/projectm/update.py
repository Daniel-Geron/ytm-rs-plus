"""Refresh vendor/projectm from a projectM checkout (https://github.com/projectM-visualizer/projectm).

    git clone --depth 1 https://github.com/projectM-visualizer/projectm.git pm
    git -C pm submodule update --init --depth 1 vendor/projectm-eval
    python vendor/projectm/update.py pm

Copies what build.rs compiles (libprojectM without its playlist library and SDL test UI,
plus glad, glm, hlslparser, projectm-eval and stb_image) and writes the headers projectM's
CMake would generate for a static, desktop-OpenGL build: config.h, the API's version and
export headers, and the shaders as C++ string resources. Nothing here is edited by hand.
"""

import pathlib
import re
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
SOURCE_EXT = {".c", ".cpp", ".h", ".hpp", ".inl"}


def copy_tree(src: pathlib.Path, dst: pathlib.Path, keep=lambda p: p.suffix in SOURCE_EXT, skip_dirs=()):
    for p in sorted(src.rglob("*")):
        rel = p.relative_to(src)
        if p.is_dir() or any(part in skip_dirs for part in rel.parts) or not keep(p):
            continue
        out = dst / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(p, out)


def write(path: pathlib.Path, text: str):
    path.write_text(text, encoding="utf-8", newline="\n")


def read(path: pathlib.Path) -> str:
    return path.read_text(encoding="utf-8")


def shader_string(path: pathlib.Path) -> str:
    """`static std::string k<Name> = R"(...)";`, as GenerateShaderResourcesScript.cmake writes it."""
    return f'static std::string k{path.stem} = R"(\n{read(path)})";\n\n'


def main(pm: pathlib.Path):
    version = re.search(r"project\(libprojectM\b[^)]*?VERSION\s+([0-9.]+)", read(pm / "CMakeLists.txt")).group(1)
    commit = subprocess.run(["git", "-C", str(pm), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    eval_commit = subprocess.run(["git", "-C", str(pm / "vendor/projectm-eval"), "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()

    for d in ["src", "vendor", "generated"]:
        shutil.rmtree(HERE / d, ignore_errors=True)

    lib = pm / "src/libprojectM"
    copy_tree(lib, HERE / "src/libprojectM")
    copy_tree(pm / "src/api/include", HERE / "src/api/include", keep=lambda p: p.suffix == ".h")
    for f in ["include/glad/gl.h", "include/glad/wgl.h", "include/KHR/khrplatform.h", "src/gl.c", "src/wgl.c"]:
        (HERE / "vendor/glad" / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(pm / "vendor/glad" / f, HERE / "vendor/glad" / f)
    # glm is header-only; projectM uses none of its experimental gtx part.
    copy_tree(pm / "vendor/glm", HERE / "vendor/glm", keep=lambda p: p.suffix in {".hpp", ".inl", ".h"} and p.name != "ext.hpp", skip_dirs=("gtx",))
    copy_tree(pm / "vendor/hlslparser/src", HERE / "vendor/hlslparser/src")
    shutil.copyfile(pm / "vendor/hlslparser/LICENSE", HERE / "vendor/hlslparser/LICENSE")
    ev = pm / "vendor/projectm-eval"
    copy_tree(ev / "projectm-eval", HERE / "vendor/projectm-eval/projectm-eval", keep=lambda p: p.suffix in SOURCE_EXT | {".y", ".l"})
    shutil.copyfile(ev / "LICENSE.md", HERE / "vendor/projectm-eval/LICENSE.md")
    copy_tree(pm / "vendor/stb_image", HERE / "vendor/stb_image")
    shutil.copyfile(pm / "LICENSE.txt", HERE / "LICENSE.txt")

    gen = HERE / "generated"
    (gen / "projectM-4").mkdir(parents=True)
    write(gen / "config.h", 
        "#pragma once\n\n/* #undef USE_GLES */\n#define PROJECTM_USE_THREADS 0\n"
        f'#define VERSION "{version}"\n/* #undef PROJECTM_FILESYSTEM_USE_BOOST */\n'
        "#define PROJECTM_FILESYSTEM_NAMESPACE std\n#define PROJECTM_FILESYSTEM_INCLUDE <filesystem>\n"
    )
    major, minor, patch = version.split(".")
    write(gen / "projectM-4/version.h", 
        "#pragma once\n\n"
        f"#define PROJECTM_VERSION_MAJOR {major}\n#define PROJECTM_VERSION_MINOR {minor}\n#define PROJECTM_VERSION_PATCH {patch}\n"
        f'#define PROJECTM_VERSION_STRING "{version}"\n#define PROJECTM_VERSION_VCS "{commit[:12]}"\n'
    )
    # A static build: every export macro is empty (GenerateExportHeader with *_STATIC_DEFINE).
    for name, macro in [("projectM_export.h", "PROJECTM"), ("projectM_cxx_export.h", "PROJECTM_CXX")]:
        write(gen / "projectM-4" / name, 
            f"#pragma once\n\n#define {macro}_EXPORT\n#define {macro}_NO_EXPORT\n"
            f"#define {macro}_DEPRECATED __declspec(deprecated)\n#define {macro}_DEPRECATED_EXPORT {macro}_DEPRECATED\n"
            f"#define {macro}_DEPRECATED_NO_EXPORT {macro}_DEPRECATED\n"
        )

    # MilkdropPreset/GenerateStaticShaders.cmake
    shaders = re.search(r"set\(SHADER_FILES(.*?)\)", read(lib / "MilkdropPreset/CMakeLists.txt"), re.S).group(1).split()
    contents, declarations, definitions = "", "", ""
    for s in shaders:
        p = lib / "MilkdropPreset" / s
        accessor = re.sub(r"Glsl[0-9]+", "", p.stem)
        contents += shader_string(p)
        declarations += f"    std::string Get{accessor}();\n"
        definitions += f"DECLARE_SHADER_ACCESSOR{'_NO_HEADER' if p.suffix == '.inc' else ''}({accessor});\n"
    hpp = read(lib / "MilkdropPreset/MilkdropStaticShaders.hpp.in").replace("@STATIC_SHADER_ACCESSOR_DECLARATIONS@", declarations)
    cpp = read(lib / "MilkdropPreset/MilkdropStaticShaders.cpp.in").replace("@STATIC_SHADER_CONTENTS@", contents).replace("@STATIC_SHADER_ACCESSOR_DEFINITIONS@", definitions)
    write(gen / "MilkdropStaticShaders.hpp", hpp)
    write(gen / "MilkdropStaticShaders.cpp", cpp)

    # cmake/GenerateShaderResourcesScript.cmake, for the transitions and the user sprites
    template = read(pm / "cmake/ShaderResources.hpp.in")
    for cmake, out, var in [("Renderer/CMakeLists.txt", "BuiltInTransitionsResources.hpp", "TRANSITION_SHADER_FILES"), ("UserSprites/CMakeLists.txt", "SpriteShaders.hpp", "SPRITE_SHADER_FILES")]:
        files = re.search(rf"set\({var}(.*?)\)", read(lib / cmake), re.S).group(1).split()
        body = "".join(shader_string(lib / pathlib.Path(cmake).parent / f) for f in files)
        write(gen / out, template.replace("@STATIC_SHADER_CONTENTS@", body))

    write(HERE / "VERSION", f"projectM {version} at {commit}\nprojectm-eval at {eval_commit}\n")
    print(f"projectM {version} ({commit[:12]}), projectm-eval {eval_commit[:12]}")


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]).resolve())
