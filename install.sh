#!/bin/sh
# shellcheck shell=dash
#
# Humbled Installer — Hardware-Enforced SSH Authentication
# https://github.com/ideo-org/humbled
#
# Usage:
#   curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash
#   curl -sSL https://raw.githubusercontent.com/ideo-org/humbled/main/install.sh | sudo bash -s -- v1.0.0
#

set -u

GITHUB_ORG=ideo-org
GITHUB_REPO=humbled

VERSION=${1:-""}
HUMBLED_HTTP_REQUEST_CLI=${HUMBLED_HTTP_REQUEST_CLI:="curl"}
HUMBLED_LOC=${HUMBLED_LOC:-"/tmp/humbled-binary"}
HUMBLED_INSTALL_LOC=${HUMBLED_INSTALL_LOC:-"/usr/local/bin"}

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

print_banner() {
    printf "${BLUE}"
    cat << 'EOF'
    _    _           _                   _           _   
   | |  | |         | |                 | |         | |  
   | |__| | ___  ___| |_ _ __ _   _  ___| |__   ___ | |_ 
   |  __  |/ _ \/ __| __| '__| | | |/ __| '_ \ / _ \| __|
   | |  | |  __/ (__| |_| |  | |_| | (__| | | | (_) | |_ 
   |_|  |_|\___|\___|\__|_|   \__,_|\___|_| |_|\___/ \__|
   
EOF
    printf "${NC}"
    echo "Hardware-Enforced SSH Authentication"
    echo ""
}

log_info() {
    printf "${GREEN}[INFO]${NC} %s\n" "$1"
}

log_warn() {
    printf "${YELLOW}[WARN]${NC} %s\n" "$1"
}

log_error() {
    printf "${RED}[ERROR]${NC} %s\n" "$1"
}

detect_os_info() {
    OSARCH=$(uname -m | awk '{
        if ($0 ~ /arm64|aarch64/) print "aarch64";
        else if ($0 ~ /x86_64|amd64/) print "x86_64";
        else print "unsupported_arch"
    }')
    export OSARCH

    OSNAME=$(uname -s | awk '{
        if ($1 == "Darwin") print "apple-darwin";
        else if ($1 == "Linux") print "unknown-linux-gnu";
        else print "unsupported_os"
    }')
    export OSNAME

    if [ "$OSNAME" = "unsupported_os" ] || [ "$OSARCH" = "unsupported_arch" ]; then
        log_error "Unsupported OS or architecture: $OSNAME / $OSARCH"
        echo "Check if our latest releases support your platform:"
        echo "  https://github.com/${GITHUB_ORG}/${GITHUB_REPO}/releases/latest"
        exit 1
    fi

    log_info "Detected: $OSARCH-$OSNAME"
}

get_latest_release() {
    local tag_regex='v[0-9]+\.[0-9]+\.[0-9]+(-[a-zA-Z0-9]+(\.[a-zA-Z0-9]+)*)*'
    local release_url="https://api.github.com/repos/${GITHUB_ORG}/${GITHUB_REPO}/releases/latest"
    local latest_release=""

    log_info "Fetching latest release from GitHub..."

    if [ "$HUMBLED_HTTP_REQUEST_CLI" = "curl" ]; then
        latest_release=$(curl -s "$release_url" | grep '"tag_name"' | grep -E -i "\"$tag_regex\"" | awk 'NR==1{print $2}' | sed -n 's/"\(.*\)",/\1/p')
    else
        latest_release=$(wget -q --header="Accept: application/json" -O - "$release_url" | grep '"tag_name"' | grep -E -i "\"$tag_regex\"" | awk 'NR==1{print $2}' | sed -n 's/"\(.*\)",/\1/p')
    fi

    if [ -z "$latest_release" ]; then
        log_error "Could not determine latest release version"
        log_warn "You may need to specify a version manually:"
        echo "  curl -sSL ... | bash -s -- v1.0.0"
        exit 1
    fi

    log_info "Latest release: $latest_release"
    VERSION="$latest_release"
}

download_and_install() {
    local archive_suffix="tar.gz"
    local archive_name="humbled-${VERSION}-${OSARCH}-${OSNAME}.${archive_suffix}"
    local download_url="https://github.com/${GITHUB_ORG}/${GITHUB_REPO}/releases/download/${VERSION}/${archive_name}"
    
    log_info "Downloading: $download_url"
    
    # Download archive
    if [ "$HUMBLED_HTTP_REQUEST_CLI" = "curl" ]; then
        if ! curl -sSL -f -o "${HUMBLED_LOC}.tar.gz" "$download_url"; then
            log_error "Download failed. The release may not exist for your platform."
            echo "Available releases: https://github.com/${GITHUB_ORG}/${GITHUB_REPO}/releases"
            exit 1
        fi
    else
        if ! wget -q -O "${HUMBLED_LOC}.tar.gz" "$download_url"; then
            log_error "Download failed. The release may not exist for your platform."
            echo "Available releases: https://github.com/${GITHUB_ORG}/${GITHUB_REPO}/releases"
            exit 1
        fi
    fi

    log_info "Extracting binaries..."
    
    # Extract to temp directory
    mkdir -p "$HUMBLED_LOC"
    tar -xzf "${HUMBLED_LOC}.tar.gz" -C "$HUMBLED_LOC"
    
    # Install binaries
    log_info "Installing to $HUMBLED_INSTALL_LOC..."
    
    for binary in humbled humbled-agent humbled-signer humbled-xous-bridge; do
        if [ -f "$HUMBLED_LOC/$binary" ]; then
            chmod +x "$HUMBLED_LOC/$binary"
            cp "$HUMBLED_LOC/$binary" "$HUMBLED_INSTALL_LOC/"
            log_info "Installed: $binary"
        fi
    done
    
    # Cleanup
    rm -rf "${HUMBLED_LOC}.tar.gz" "$HUMBLED_LOC"
    
    # Verify installation
    if command -v humbled >/dev/null 2>&1; then
        log_info "Installation successful!"
        echo ""
        humbled --version 2>/dev/null || true
    else
        log_error "Installation failed or binary not in PATH"
        exit 1
    fi
}

print_post_install() {
    echo ""
    printf "${GREEN}╔══════════════════════════════════════════════════════════════════╗${NC}\n"
    printf "${GREEN}║                    Installation Complete!                        ║${NC}\n"
    printf "${GREEN}╚══════════════════════════════════════════════════════════════════╝${NC}\n"
    echo ""
    echo "Quick Start:"
    echo ""
    echo "  1. Start the simulator (dev mode, no hardware needed):"
    echo "     ${GREEN}humbled simulator${NC}"
    echo ""
    echo "  2. Configure SSH (~/.ssh/config):"
    echo "     Host humbled-target"
    echo "         HostName <your-server>"
    echo "         IdentityAgent /tmp/humbled-ssh-agent.sock"
    echo "         IdentityFile ~/.humbled/keys/demo.pub"
    echo ""
    echo "  3. Connect:"
    echo "     ${GREEN}ssh humbled-target${NC}"
    echo ""
    echo "Documentation:"
    echo "  - README:     https://github.com/ideo-org/humbled#readme"
    echo "  - Demo:       https://github.com/ideo-org/humbled/blob/main/docs/humbled/demo.md"
    echo "  - Web Console: https://app.humbled.ideomind.org"
    echo ""
    echo "Community & Support:"
    echo "  - ⭐ Star us:  https://github.com/ideo-org/humbled"
    echo "  - 🐛 Issues:   https://github.com/ideo-org/humbled/issues"
    echo ""
}

main() {
    print_banner

    # Check for curl or wget
    if ! command -v curl >/dev/null 2>&1 && ! command -v wget >/dev/null 2>&1; then
        log_error "Either curl or wget is required"
        exit 1
    fi

    # Use wget if curl not available
    if ! command -v curl >/dev/null 2>&1; then
        HUMBLED_HTTP_REQUEST_CLI="wget"
    fi

    detect_os_info

    # Get version if not specified
    if [ -z "$VERSION" ]; then
        get_latest_release
    fi

    log_info "Installing Humbled $VERSION..."
    download_and_install
    print_post_install
}

main "$@" || exit 1
