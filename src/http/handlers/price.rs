use laravel::cache;
use laravel::config::Section;
use laravel::http::client;
use laravel::prelude::*;
use serde_json::Value;

use crate::config::services::Prices;

const CURRENCIES: &str = "usd,aed,ars,aud,bdt,bhd,bmd,brl,cad,chf,clp,cny,czk,dkk,eur,gbp,gel,hkd,huf,idr,ils,inr,jpy,\
    krw,kwd,lkr,mmk,mxn,myr,ngn,nok,nzd,php,pkr,pln,ron,rub,sar,sek,sgd,thb,try,twd,uah,vef,vnd,zar";

/// What one KAS costs, refreshed once a minute.
pub async fn show(prices: Section<Prices>) -> laravel::Result<Json<Value>> {
    let price = cache::remember("price", 1.minute(), async || {
        let response = client::get(&prices.url)
            .query([("ids", "kaspa"), ("vs_currencies", CURRENCIES)])
            .ensure_successful()
            .await?;

        Ok(response.json::<Value>()?)
    })
    .await?;

    Ok(Json(price))
}
