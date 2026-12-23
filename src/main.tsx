import React from 'react';
import ReactDOM from 'react-dom/client';
import './styles/theme.css';
import { BarApp } from './windows/BarApp';
import { PanelApp } from './windows/PanelApp';
import { SwitcherApp } from './windows/SwitcherApp';
import { ExplorerApp } from './windows/ExplorerApp';

const params = new URLSearchParams(window.location.search);
const win = params.get('window') || 'bar';

function Root() {
  if (win === 'panel') return <PanelApp />;
  if (win === 'switcher') return <SwitcherApp />;
  if (win === 'explorer') return <ExplorerApp />;
  return <BarApp />;
}

ReactDOM.createRoot(document.getElementById('root')!).render(
  <React.StrictMode>
    <Root />
  </React.StrictMode>,
);
