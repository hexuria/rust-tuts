// Lesson section 3: Outlives bounds and implied bounds
// expect-warning: outlives requirements can be inferred
// `T: 'a` on the struct is redundant; the allow-by-default lint says so when enabled.
#![warn(explicit_outlives_requirements)]

pub struct Ref<'a, T: 'a> {
    pub r: &'a T,
}
