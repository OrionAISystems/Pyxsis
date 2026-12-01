#!/usr/bin/env bash
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"
output=$(realpath -m -- "${1:?Specify a new package output directory}")
mkdir -- "$output"

# Build only the tracked source at HEAD. No host caches, credentials or
# ignored assets enter the container.
git archive HEAD | docker run --rm -i \
    --env GITHUB_REF_TYPE --env GITHUB_REF_NAME \
    --volume "$output:/out" archlinux:base-devel bash -euo pipefail -c '
    mkdir /work
    tar -xf - -C /work
    pacman -Syu --noconfirm --needed glibc gcc-libs webkit2gtk-4.1 libayatana-appindicator xdg-desktop-portal-kde wl-clipboard xdg-utils librsvg rustup nodejs npm desktop-file-utils
    useradd -m builder
    chown -R builder:builder /work
    cd /work/packaging/arch
    runuser -u builder -- rustup toolchain install stable --profile minimal
    runuser -u builder -- env PKGEXT=.pkg.tar.zst makepkg --noconfirm
    packages=(pyxsis-[0-9]*-x86_64.pkg.tar.zst)
    [[ ${#packages[@]} == 1 && -f ${packages[0]} ]]
    package=${packages[0]}
    read -r package_name package_version < <(pacman -Qp -- "$package")
    [[ $package_name == pyxsis && $package == "$package_name-$package_version-x86_64.pkg.tar.zst" ]]
    if [[ ${GITHUB_REF_TYPE:-} == tag ]]; then
        [[ $GITHUB_REF_NAME == "v${package_version%-*}" ]]
    fi
    desktop-file-validate /work/src-tauri/linux/com.orionaisystems.pyxsis.desktop
    pacman -U --needed --noconfirm -- "$package"
    pacman -Qk pyxsis
    pyxsis-cli --version
    install -m644 -- "$package" /out/
    cd /out
    sha256sum --binary "$package" > "$package.sha256"
    sha256sum --strict --check "$package.sha256"
'
