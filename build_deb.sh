#/bin/sh

apt-get -y install build-essential devscripts
# c3c, the compiler of the library, is not in Debian: build it from source
command -v c3c >/dev/null || sh c3/tools/build-c3c.sh
mk-build-deps --install --remove debian/control --tool "apt-get -y --no-install-recommends"
apt-get -y -f install
debuild -us -uc -b -I.git -i'\.git/'
