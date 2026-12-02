# base image is rust v1, on alpine 3.24
FROM rust:1-alpine3.24

# all the future docker instructions will occur in the app directory, to avoid messing with the base image
WORKDIR /app

# copy everything in this local directory '.' to /app, which is also called '.', since our WORKDIR = /app
COPY . ./

# build the app, obviously
RUN cargo build --release

# purely documentational but nice to add
EXPOSE 1234

# must use CMD, because CMD only runs AFTER the image is fully built, avoiding strange behaviour
CMD [ "cargo", "run", "--release" ]
