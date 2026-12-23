use super::*;

#[test]
fn typography_roles_have_distinct_hierarchy() {
    let theme = Theme::default();
    let title = theme.font(Role::Title);
    let heading = theme.font(Role::Heading);
    let body = theme.font(Role::Body);
    let label = theme.font(Role::Label);
    assert_eq!(title.font_size, FontSize::Px(64.0));
    assert_eq!(heading.font_size, FontSize::Px(30.0));
    assert_eq!(body.font_size, FontSize::Px(16.0));
    assert_eq!(label.font_size, FontSize::Px(12.0));
}
