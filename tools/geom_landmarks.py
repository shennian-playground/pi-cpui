#!/usr/bin/env python3
"""Expand geom_cpui landmarks from web elements.json (1280)."""
import json,sys
els=json.load(open('/tmp/geom/1280/elements.json'))
def find(text=None,cls=None,y=None):
    for e in els:
        if text and text not in e.get('text',''): continue
        if cls and cls not in e.get('cls',''): continue
        if y is not None and abs(e['y']-y)>2: continue
        if e['x']>=1280: continue
        return e
    return None
specs={
 'cell_history':dict(text='完整历史'), 'cell_title':dict(text='生成标题'),
 'cell_agents':dict(text='Agents'), 'cell_system':dict(text='系统'),
 'cell_tools':dict(text='工具'), 'process_header':dict(text='1 条消息'),
 'model_head':dict(text='lingsante-3.1-flash',y=172),
 'controls':dict(cls='chat-input-controls'), 'model_selector':dict(cls='model-selector'),
 'send_button':dict(text='发送'), 'textarea':dict(cls='chat-input-textarea'),
}
out={}
for k,s in specs.items():
    e=find(**s)
    print(k, e and (round(e['x'],1),round(e['y'],1),round(e['w'],1),round(e['h'],1),e['cls'][:30]))
    if e: out[k]=e
json.dump(out,open('/tmp/geom_landmarks.json','w'),ensure_ascii=False)
