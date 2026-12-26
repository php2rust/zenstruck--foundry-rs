# The PHP oracle of the "kernel" recorder: PHP with ext-mongodb, which
# MongoDB ODM needs. Recording only; never deployed.
FROM php:8.4.27-cli-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends libssl-dev pkg-config \
    && pecl install mongodb-2.6.0 \
    && docker-php-ext-enable mongodb \
    && rm -rf /var/lib/apt/lists/* /tmp/pear
