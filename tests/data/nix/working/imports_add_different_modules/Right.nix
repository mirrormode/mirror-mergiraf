{ inputs, ... }:

{
  imports = [
    ./nixpkgs.nix
    inputs.home-manager.nixosModules.default
    ./xdg.nix
  ];
}
