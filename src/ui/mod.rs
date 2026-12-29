
use eframe::egui;

struct Tab{
title: String,
url: String
}
struct Seren{
    tabs: Vec<Tab>,
    active_tab: usize
}
impl Default for Seren{
fn default() -> Self {   
    Seren{
     tabs:vec![Tab{

        title: String::from("New Tab"),
         
         url:String::from("https://exmaple.com"),
     }],
     active_tab:0
    }
}
}
pub fn run() -> eframe::Result<()>{
    eframe::run_native(
        "Seren",
        eframe::NativeOptions::default(),
        Box::new(|_cc| Ok(Box::new(Seren::default()))),
    )
}

 impl eframe::App for Seren{
    fn ui(
        &mut self,
    ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,)
        
        {
         egui::CentralPanel::default().show(ui, |ui|{
ui.heading("SEREN PLAYER");
});

egui::Panel::top("tabs_panel").show(ui, |ui|{

    ui.horizontal(|ui|{

        ui.heading("Tabs");
        ui.button("+");

        for (index, tabs) in self.tabs.iter().enumerate(){


          let checked = index == self.active_tab;

            ui.selectable_label(checked, &tabs.title);
        }

        if ui.button("+").clicked(){self.tabs.push(Tab { title: ("Kasaivx").to_string(), url: ("https://github.com/Kasaivx").to_string()});}


    })

    });


        }

        }
    
 
/* 
 */
