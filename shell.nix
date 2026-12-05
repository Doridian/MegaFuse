# A shell for building and playing on NixOS (`nix-shell`): the libraries
# the build links (pkg-config finds them) and the ones the port loads at
# run time (winit, wgpu and cpal dlopen them, so they go on
# LD_LIBRARY_PATH).  Rust comes from rustup, outside it.
{ pkgs ? import <nixpkgs> { } }:
let
  runtime = with pkgs; [
    alsa-lib
    libGL
    libxkbcommon
    vulkan-loader
    wayland
    libx11
    libxcursor
    libxi
    libxrandr
  ];
in
pkgs.mkShell {
  packages = with pkgs; [ pkg-config python3 uv ];
  buildInputs = [ pkgs.zlib ] ++ runtime;
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtime;
}
