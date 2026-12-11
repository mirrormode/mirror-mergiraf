{ inputs, ... }:

{
  imports = [
    ./nixpkgs.nix
    ./tldr.nix
    inputs.home-manager.nixosModules.default
    ./xdg.nix
  ];
}
