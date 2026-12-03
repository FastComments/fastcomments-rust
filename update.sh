#!/bin/bash

set -e

# FastComments openapi-generator build. Downloaded on demand.
JAR_BUILD="fastcomments-build-20261203"
JAR_URL="https://github.com/winrid/openapi-generator/releases/download/$JAR_BUILD/openapi-generator-cli.jar"
JAR_FILE="./openapi-generator-cli-$JAR_BUILD.jar"

[ -f "$JAR_FILE" ] || wget -q "$JAR_URL" -O "$JAR_FILE"

# Remove previously generated code
rm -rf ./client

# Try to download the OpenAPI spec from the running FastComments server
SPEC_FILE="./openapi.json"
# wget truncates its output file on failure, so download next to the committed spec first.
if wget -q http://localhost:3001/js/swagger.json -O ./openapi.json.tmp; then
    echo "Downloaded OpenAPI spec from running server"
    mv ./openapi.json.tmp "$SPEC_FILE"
else
    echo "Server not running, using local OpenAPI spec"
    rm -f ./openapi.json.tmp
fi

# Generate the Rust client using openapi-generator
java -jar "$JAR_FILE" generate \
    -i "$SPEC_FILE" \
    -g rust \
    -o ./client \
    --additional-properties=useSingleRequestParameter=true,disallowAdditionalPropertiesIfNotPresent=false \
    -c config.json \
    -t .openapi-generator/templates

echo "Generated Rust client in ./client"

# Fix import paths for nested module structure
echo "Fixing import paths..."
find ./client/src -type f -name "*.rs" -exec sed -i 's/use crate::{apis::ResponseContent, models}/use crate::client::{apis::ResponseContent, models}/g' {} \;
find ./client/src -type f -name "*.rs" -exec sed -i 's/use crate::models;/use crate::client::models;/g' {} \;
find ./client/src -type f -name "*.rs" -exec sed -i 's/crate::apis::urlencode/crate::client::apis::urlencode/g' {} \;

# Remove files that prevent cargo publish from including client directory
echo "Removing client/.gitignore and client/Cargo.toml..."
rm -f ./client/.gitignore ./client/Cargo.toml

echo "Client generation complete!"
