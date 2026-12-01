//! Fixed public provenance and content digests. Never infer compatibility from matching loaders.
pub(super) struct Pin {
    pub version: &'static str,
    pub commit: &'static str,
    pub url: &'static str,
    pub bytes: u64,
    pub files: usize,
    pub sha256: &'static str,
    pub required: &'static [(&'static str, &'static str)],
}
pub(super) const V4_18_42: Pin = Pin {
    version: "v4.18.42",
    commit: "9335843246e3b7a17944861f3ac8731a259732c2",
    url: "https://github.com/noctisynth/NapCatQQ/releases/download/v4.18.42/NapCat.Framework.zip",
    bytes: 36_823_348,
    files: 679,
    sha256: "118d66bb4849b7fcec05a4cafc9e33ed44f9236d56661f7097aba2ab3081df2e",
    required: &V4_18_42_REQUIRED,
};
const V4_18_42_COMMON: [(&str, &str); 7] = required_with_cjs(
    "258b9b5738d76240d8df4e5e3e54f4ce6dd607bd0037fe9381bd7dc97fcbe42c",
    "19ba6bc8ec3a1a7c705c0d3b7e16c08e09ab9bf17ef5b3639b9ed2fef15cdfa0",
);
const V4_18_42_REQUIRED: [(&str, &str); 11] = [
    V4_18_42_COMMON[0],
    V4_18_42_COMMON[1],
    V4_18_42_COMMON[2],
    V4_18_42_COMMON[3],
    V4_18_42_COMMON[4],
    V4_18_42_COMMON[5],
    V4_18_42_COMMON[6],
    (
        "package.json",
        "abce2924f10c57cbd55fed0b2e59f6ffde6fd9d27b1ea7ebac26e77fa973c4c7",
    ),
    DARWIN_ARM64_REQUIRED[0],
    DARWIN_ARM64_REQUIRED[1],
    DARWIN_ARM64_REQUIRED[2],
];
pub(super) const V4_18_41: Pin = Pin {
    version: "v4.18.41",
    commit: "859eb530c5801577633c2c3ae871d23586edf281",
    url: "https://github.com/noctisynth/NapCatQQ/releases/download/v4.18.41/NapCat.Framework.zip",
    bytes: 36_738_019,
    files: 680,
    sha256: "3c526f5789ff6cc56d78381eb10536c8273fe394d227187b27dea94b59965822",
    required: &V4_18_41_REQUIRED,
};
// Preserve the Windows members while explicitly pinning the Apple Silicon payloads.
// Artifact identity does not establish platform or API compatibility.
const V4_18_41_COMMON: [(&str, &str); 7] =
    required("cd9da7415cafcc93cde124e7b91c9242b0617c6b9a32710d4ab5d5c8bbf0b666");
const V4_18_41_REQUIRED: [(&str, &str); 11] = [
    V4_18_41_COMMON[0],
    V4_18_41_COMMON[1],
    V4_18_41_COMMON[2],
    V4_18_41_COMMON[3],
    V4_18_41_COMMON[4],
    V4_18_41_COMMON[5],
    V4_18_41_COMMON[6],
    (
        "package.json",
        "abce2924f10c57cbd55fed0b2e59f6ffde6fd9d27b1ea7ebac26e77fa973c4c7",
    ),
    DARWIN_ARM64_REQUIRED[0],
    DARWIN_ARM64_REQUIRED[1],
    DARWIN_ARM64_REQUIRED[2],
];
// Static audit found these native bytes identical in the two fixed archives.
// Sharing their identities does not share either release's online compatibility.
const DARWIN_ARM64_REQUIRED: [(&str, &str); 3] = [
    (
        "native/napi2native/napi2native.darwin.arm64.node",
        "5a48995703afbb2889c73ee4624b1df41dc5fbc563e77d9224aa5f2aec048953",
    ),
    (
        "native/packet/MoeHoo.darwin.arm64.node",
        "72e9c8ca9ba48f5e3e8ffd5182d57e3f567dcd71331b04fd3aacdf1c4b36e7bf",
    ),
    (
        "native/ffmpeg/ffmpegAddon.darwin.arm64.node",
        "c578932c04b40e36b32601a86d3833dbd9892df13bd13dbe9355623da0144cbf",
    ),
];
pub(super) const V4_18_38: Pin = Pin {
    version: "v4.18.38",
    commit: "bbd0d2aca3d470c20b33b1d4f95123335633bf26",
    url: "https://github.com/noctisynth/NapCatQQ/releases/download/v4.18.38/NapCat.Framework.zip",
    bytes: 36_728_573,
    files: 680,
    sha256: "45ef7f46aa78588c636044b6226b4b1847e31287ab6ec36b2d48adaa9785097b",
    required: &V4_18_38_REQUIRED,
};
const V4_18_38_COMMON: [(&str, &str); 7] =
    required("f79260cb7e6c4b579a4346ffd39a91a33ea73f9b7cd44d9ce204ab471096601a");
const V4_18_38_REQUIRED: [(&str, &str); 11] = [
    V4_18_38_COMMON[0],
    V4_18_38_COMMON[1],
    V4_18_38_COMMON[2],
    V4_18_38_COMMON[3],
    V4_18_38_COMMON[4],
    V4_18_38_COMMON[5],
    V4_18_38_COMMON[6],
    (
        "package.json",
        "a4a29f9ecd82642d73d6f778a06e3a72531a2e52fc925fc0f46ed23519976ceb",
    ),
    DARWIN_ARM64_REQUIRED[0],
    DARWIN_ARM64_REQUIRED[1],
    DARWIN_ARM64_REQUIRED[2],
];
pub(super) const V4_18_37: Pin = Pin {
    version: "v4.18.37",
    commit: "ff9a829e29038eeec3e23b062ec90c838fc9efa3",
    url: "https://github.com/noctisynth/NapCatQQ/releases/download/v4.18.37/NapCat.Framework.zip",
    bytes: 36_723_625,
    files: 680,
    sha256: "59d9538c1f1b66ff1269c362069fcd7d1b1d6793c35255ae80e699b91e37401c",
    required: &required("dcc02d22e4ec2390c0bd1a082e44ac4bd37a02b69fddbc0846cdebcf3023f9ac"),
};
const fn required(mjs: &'static str) -> [(&'static str, &'static str); 7] {
    required_with_cjs(
        "0bacde790aa4081b3a2d3b18faae3dee39f43b44d9fe1f622602fd2604a74887",
        mjs,
    )
}
const fn required_with_cjs(
    cjs: &'static str,
    mjs: &'static str,
) -> [(&'static str, &'static str); 7] {
    [
        (
            "napimain.exe",
            "116a7da5a0887244a4946472062a0cb0b866e353924808b659ff7d109b5ffe69",
        ),
        (
            "napiloader.dll",
            "f7dba30fc165ac013e4b9114df851d4c7dbb7853d05175df5050c7886e9d5311",
        ),
        (
            "nativeLoader.cjs",
            "98e12440f27444c686de8087bd69381bb3f3e7e567870a90507f5976e0b3e38f",
        ),
        ("napcat.cjs", cjs),
        ("napcat.mjs", mjs),
        (
            "native/napi2native/napi2native.win32.x64.node",
            "46780f9cc420a840318179b26cbb551357d2ae986dd8df960ef1a49656181fcc",
        ),
        (
            "native/packet/MoeHoo.win32.x64.node",
            "fb62bff4d093b892bbe5c5dc4197a226881689e43f6d438a66895fa7cdbb90f1",
        ),
    ]
}
