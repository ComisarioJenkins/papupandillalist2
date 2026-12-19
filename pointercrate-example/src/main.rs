use maud::html;
use pointercrate_core::localization::LocalesLoader;
use pointercrate_core::pool::PointercratePool;
use pointercrate_core::{error::CoreError, localization::tr};
use pointercrate_core_api::{error::ErrorResponder, maintenance::MaintenanceFairing, preferences::PreferenceManager};
use pointercrate_core_macros::localized_catcher;
use pointercrate_core_pages::{
    footer::{Footer, FooterColumn, Link},
    navigation::{NavigationBar, TopLevelNavigationBarItem},
    PageConfiguration,
};
use pointercrate_demonlist::LIST_ADMINISTRATOR;
use pointercrate_demonlist_api::GeolocationProvider;
use pointercrate_demonlist_pages::account::{
    demons::DemonsTab, list_integration::ListIntegrationTab, players::PlayersPage, records::RecordsPage,
};
use pointercrate_user::MODERATOR;
use pointercrate_user_pages::account::{profile::ProfileTab, users::UsersTab, AccountPageConfig};
use rocket::{async_trait, fs::FileServer, response::Redirect, serde, uri, Request};
use std::net::IpAddr;
use unic_langid::lang;
use unic_langid::subtags::Language;

#[localized_catcher]
#[rocket::catch(404)]
async fn catch_404() -> ErrorResponder {
    CoreError::NotFound.into()
}

#[localized_catcher]
#[rocket::catch(422)]
async fn catch_422() -> ErrorResponder {
    CoreError::UnprocessableEntity.into()
}

#[localized_catcher]
#[rocket::catch(401)]
async fn catch_401() -> ErrorResponder {
    CoreError::Unauthorized.into()
}

#[rocket::get("/")]
fn home() -> Redirect {
    Redirect::to(uri!("/demonlist/"))
}

const DEFAULT_LOCALE: Language = lang!("en");

struct IpWhoIsGeolocationProvider;

#[async_trait]
impl GeolocationProvider for IpWhoIsGeolocationProvider {
    async fn geolocate(&self, req: &Request<'_>) -> Option<(String, Option<String>)> {
        #[derive(serde::Deserialize)]
        struct IpWhoIsResponse {
            country_code: String,
            region_code: Option<String>,
        }

        let remote_ip: IpAddr = req.guard().await.succeeded()?;

        let resp = reqwest::get(format!("https://ipwho.is/{}", remote_ip)).await.ok()?;

        let data: IpWhoIsResponse = resp.json().await.ok()?;

        Some((data.country_code, data.region_code))
    }
}

#[rocket::launch]
async fn rocket() -> _ {
    dotenv::dotenv().unwrap();

    LocalesLoader::load(&[
        "pointercrate-core-pages/static/ftl/",
        "pointercrate-demonlist-pages/static/ftl/",
        "pointercrate-user-pages/static/ftl/",
        "pointercrate-example/static/ftl/",
    ])
    .expect("Failed to load localization files")
    .commit(DEFAULT_LOCALE);

    let pool = PointercratePool::init().await;

    let rocket = rocket::build()
        .manage(pool)
        .manage(page_configuration as fn() -> PageConfiguration)
        .register("/", rocket::catchers![catch_401, catch_404, catch_422])
        .mount("/", rocket::routes![home]);

    let mut permissions_manager = pointercrate_user::default_permissions_manager();
    permissions_manager.merge_with(pointercrate_demonlist::default_permissions_manager());

    let rocket = rocket.manage(permissions_manager);

    let preference_manager = PreferenceManager::default().with_localization();

    let rocket = rocket.manage(preference_manager);

    let rocket = rocket.manage(Box::new(IpWhoIsGeolocationProvider) as Box<dyn GeolocationProvider>);

    let account_page_config = AccountPageConfig::default()
        .with_page(ProfileTab)
        .with_page(ListIntegrationTab("https://discord.gg"))
        .with_page(UsersTab(vec![MODERATOR, LIST_ADMINISTRATOR]))
        .with_page(DemonsTab)
        .with_page(PlayersPage)
        .with_page(RecordsPage);

    let rocket = rocket.manage(account_page_config);

    let rocket = rocket.attach(MaintenanceFairing::new(false));

    let rocket = pointercrate_demonlist_api::setup(rocket);

    let rocket = pointercrate_user_api::setup(rocket);
    
    let rocket = pointercrate_demonlist_pages::setup(rocket);
    
    let rocket = pointercrate_user_pages::setup(rocket);
    rocket
        .mount("/static/core", FileServer::new("pointercrate-core-pages/static"))
        .mount("/static/demonlist", FileServer::new("pointercrate-demonlist-pages/static"))
        .mount("/static/user", FileServer::new("pointercrate-user-pages/static"))
        .mount("/static/example", FileServer::new("pointercrate-example/static"))
}

fn page_configuration() -> PageConfiguration {
    let nav_bar = NavigationBar::new("/static/example/images/logo.png")
        .with_item(
            TopLevelNavigationBarItem::new(
                Some("/demonlist/"),
                html! {
                    span {
                        (tr("nav-demonlist"))
                    }
                },
            )
            .with_sub_item(Some("/demonlist/statsviewer/"), html! { (tr("nav-demonlist.stats-viewer")) })
            .with_sub_item(Some("/demonlist/?submitter=true"), html! { (tr("nav-demonlist.record-submitter")) })
            .with_sub_item(Some("/demonlist/?timemachine=true"), html! { (tr("nav-demonlist.time-machine")) }),
        )
        .with_item(TopLevelNavigationBarItem::new(Some("/login/"), {
            html! {
                span {
                    (tr("nav-userarea"))
                }
            }
        }));

    let footer = Footer::new(html! {
        "© Copyright 2026 Papupandilla List"
        br;
        "All rights reserved"
        br;
        "Papupandilla and Papupandilla List are in no way affiliated with RobTopGamesAB ® or pointercrate.com"
    })
    .with_column(FooterColumn::LinkList {
        heading: tr("footer-demonlist"),
        links: vec![
            Link::new("/demonlist/1/", tr("footer-demonlist.top-demon")),
            Link::new(
                format!("/demonlist/{}/", pointercrate_demonlist::config::list_size() + 1),
                tr("footer-demonlist.extended-list"),
            ),
            Link::new(
                format!("/demonlist/{}/", pointercrate_demonlist::config::extended_list_size() + 1),
                tr("footer-demonlist.legacy-list"),
            ),
        ],
    })
    .with_link("https://twitter.com", tr("footer-tweet.developer"));

    PageConfiguration::new("Papupandilla List", nav_bar, footer)
        .author("ComisarioJenkins")
        .keywords("Geometry Dash, Demonlist, Papupandilla List")
}
