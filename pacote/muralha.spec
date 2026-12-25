# RPM do Muralha (Fedora). Gera a partir de um tarball do repositório:
#   git archive --prefix=muralha-1.0.0/ -o ~/rpmbuild/SOURCES/muralha-1.0.0.tar.gz HEAD
#   (cd rust && cargo vendor ../vendor)  # para build offline (mock/Koji): inclua vendor/ no tarball
#   rpmbuild -ba pacote/muralha.spec
# Sem vendor/, o %build baixa as dependências do crates.io (precisa de rede).
# O código gerado pelo Aylis (rust/generated/) vai no repositório: o build não precisa do aylis-tool.

Name:           muralha
Version:        1.0.0
Release:        1%{?dist}
Summary:        Painel de proteção do PC: firewall, SSH e USB em português simples
License:        GPL-3.0-or-later
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cargo >= 1.92
BuildRequires:  rust >= 1.92
BuildRequires:  desktop-file-utils

Requires:       firewalld
Requires:       polkit
Recommends:     usbguard
Suggests:       openssh-server

%description
Muralha mostra o que está exposto à internet e o que só a rede de casa alcança, dá uma nota de
proteção ao PC e muda o firewall (firewalld), o SSH (systemd) e o USB (USBGuard) sempre com
confirmação, risco explicado e desfazer. Fala com o sistema só por D-Bus; a senha é pedida pelo
polkit, nunca pelo app.

%prep
%autosetup

%build
cd rust
CARGO_TARGET_DIR=target cargo build --release --locked

%install
install -Dm0755 rust/target/release/muralha %{buildroot}%{_bindir}/muralha
install -Dm0644 pacote/muralha.desktop %{buildroot}%{_datadir}/applications/muralha.desktop
install -Dm0644 pacote/muralha.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/muralha.svg

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/muralha.desktop
cd rust
CARGO_TARGET_DIR=target cargo test --release --locked

%files
%license LICENSE
%doc README.md README.en.md SECURITY.md
%{_bindir}/muralha
%{_datadir}/applications/muralha.desktop
%{_datadir}/icons/hicolor/scalable/apps/muralha.svg

%changelog
* Fri Dec 25 2026 Equipe do Muralha - 1.0.0-1
- Primeira versão: Proteção, Saúde, Zonas, Ações, Presets, Histórico, Bloqueios, USB e SSH.
