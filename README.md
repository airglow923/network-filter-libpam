# pam-network-filter

Network filtering PAM for Linux

## Build & Install

Dependencies:
- make
- cargo
- rustup
- libpam (`libpam0g-dev` on Debian, `libpam-devel` on Red Hat)

```sh
make build
sudo make install
```

If you don't want to touch system libraries, specify `PREFIX` as below:

```sh
sudo make PREFIX=/usr/local install
```

If you want to run tests and build for development, run

```sh
make dev
```

## Usage

Modify [PAM](https://www.man7.org/linux/man-pages/man5/pam.d.5.html) configuration.

### Available options

```
--ip-allow
    Allow IPs. comma-separated.

    Support normal IPv4, IPv4 with subnet, and IPv4 range separated by '-'.

--user-allow
    Allow users. comma-separated.

--domain-allow
    Allow FQDNs. comma-separated.

    Conduct forward DNS lookup to find IPs associated with specified domains and
    create IP allowlist accordingly.
```

### Examples

Allow localhost only

```
auth required pam_network_filter.so --ip-allow 127.0.0.1
```

Allow username `john` only

```
auth required pam_network_filter.so --user-allow john
```

Allow connections from `google.com`

```
auth required pam_network_filter.so --domain-allow google.com
```

## Todo

- [x] IP filtering
    - [x] Allowlist
- [x] Domain filtering
    - [x] Allowlist
- [ ] MAC filtering
    - [ ] Allowlist
- [ ] Port filtering
    - [ ] Allowlist
- [x] User filtering
    - [x] Allowlist
