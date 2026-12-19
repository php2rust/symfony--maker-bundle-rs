# The PHP oracle: PHP 8.4.27, the version the other php2rust ports record
# with. Recording and comparison only; never deployed.
FROM php:8.4.27-cli-bookworm

# /work is this repository (read-only); the recorders load the packages
# from the Composer install of oracle/composer.json in /oracle
# (scripts/record.sh makes it in upstream/oracle-vendor/).
WORKDIR /work
ENTRYPOINT ["php", "-d", "display_errors=stderr"]
