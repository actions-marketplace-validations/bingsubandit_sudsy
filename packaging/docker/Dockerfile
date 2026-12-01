# The sudsy CLI image (ghcr.io/bingsubandit/sudsy), built by the `docker` job of release.yml from
# the release's linux archives: the build context holds amd64/ and arm64/ (each an unpacked
# archive) beside this file. No .NET runtime and no csharp-worker/: C# is not supported here.
FROM gcr.io/distroless/cc-debian13:nonroot
ARG TARGETARCH
LABEL org.opencontainers.image.source="https://github.com/bingsubandit/sudsy" \
      org.opencontainers.image.description="Sudsy: one formatter and linter for many languages. C# is not supported in this image (it needs a .NET runtime)." \
      org.opencontainers.image.licenses="MIT"
COPY --chmod=0755 ${TARGETARCH}/sudsy /usr/local/bin/sudsy
COPY ${TARGETARCH}/LICENSE ${TARGETARCH}/THIRD-PARTY-NOTICES.md ${TARGETARCH}/THIRD-PARTY-LICENSES.md /usr/share/doc/sudsy/
WORKDIR /work
ENTRYPOINT ["/usr/local/bin/sudsy"]
CMD ["--help"]
