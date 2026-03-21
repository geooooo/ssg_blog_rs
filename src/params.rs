pub const ASSETS_DIR: &'static str = "assets";
pub const POSTS_DIR: &'static str = "posts";

pub const TEMPLATE_NAMES: [&'static str; 1] = [
    "index.html",
];
pub const TEMPLATE_PATHS: [&'static str; 3] = [
    "ssg_blog_rs/templates/index.html",
    "ssg_blog_rs/templates/styles.css",
    "ssg_blog_rs/templates/main.js",
];

pub const POSTS_TEMP_DIR: &'static str = ".ssg_blog_rs_posts_temp";
pub const TEMP_NAME_POSTFIX: &'static str = "tmp";